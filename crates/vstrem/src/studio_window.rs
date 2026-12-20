//! Full 14-screen M3E Studio `winit` host powered by zero-copy [`StudioFrameDriver`].

use std::sync::{Arc, Mutex};
use std::time::Instant;

use accesskit_winit::Adapter as AccessKitAdapter;
use vstrem_adapters::{acquire_gpu_device_blocking, build_surface_config};
use vstrem_domain::AppEvent;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

pub use crate::studio_gpu::StudioConfig;
use crate::{
    actor::HeadlessActor,
    studio_a11y::{build_actor_accesskit_update, create_studio_a11y_adapter},
    studio_driver::StudioFrameDriver,
    studio_input::{StudioInputEvent, StudioModifiers},
    studio_winit_input::translate_window_input,
};

struct WindowGpu {
    window: Arc<Window>,
    a11y: AccessKitAdapter,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    driver: StudioFrameDriver,
}

struct StudioApp {
    config: StudioConfig,
    actor: Arc<Mutex<HeadlessActor>>,
    _event_tx: tokio::sync::mpsc::Sender<AppEvent>,
    gpu: Option<WindowGpu>,
    pending_events: Vec<StudioInputEvent>,
    mods: StudioModifiers,
    last_frame: Instant,
}

/// Launches the full 14-screen M3E Studio window backed by `HeadlessActor` & `StudioFrameDriver`.
///
/// # Errors
///
/// Returns an error string if `winit` or `wgpu` initialization fails.
pub fn run_studio_window(
    config: StudioConfig,
    actor: Arc<Mutex<HeadlessActor>>,
    event_tx: tokio::sync::mpsc::Sender<AppEvent>,
) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| format!("studio event loop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = StudioApp {
        config,
        actor,
        _event_tx: event_tx,
        gpu: None,
        pending_events: Vec::new(),
        mods: StudioModifiers::NONE,
        last_frame: Instant::now(),
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("studio run_app: {e}"))
}

impl ApplicationHandler for StudioApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("vstrem — Studio M3E")
            .with_visible(false)
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.config.width,
                self.config.height,
            ));
        let Ok(win) = event_loop.create_window(attrs).map(Arc::new) else {
            event_loop.exit();
            return;
        };
        let a11y = create_studio_a11y_adapter(
            event_loop,
            &win,
            Arc::clone(&self.actor),
            self.config.locale,
        );
        win.set_visible(true);
        match init_window_gpu(win, a11y, self.config) {
            Ok(gpu) => {
                if let Ok(mut guard) = self.actor.lock() {
                    guard.set_pipewire_mode(gpu.driver.dual.pipewire_transport_mode());
                }
                self.gpu = Some(gpu);
            }
            Err(err) => {
                tracing::error!(error = %err, "studio_window_gpu_init_failed");
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let Some(gpu) = &mut self.gpu {
            gpu.a11y.process_event(&gpu.window, &event);
        }
        match &event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.handle_resize(size.width, size.height),
            WindowEvent::RedrawRequested => self.render_frame(),
            _ => {
                if let Some(ev) = translate_window_input(&mut self.mods, &event) {
                    self.pending_events.push(ev);
                }
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(gpu) = &self.gpu else {
            return;
        };
        let fps_cap = self
            .actor
            .lock()
            .map_or(90, |g| g.state().system.target_fps_cap);
        let interval = crate::runtime::frame_interval_for_fps_cap(fps_cap);
        let next_deadline = self.last_frame + interval;
        let now = Instant::now();
        if now >= next_deadline {
            gpu.window.request_redraw();
            event_loop.set_control_flow(ControlFlow::WaitUntil(now + interval));
        } else {
            event_loop.set_control_flow(ControlFlow::WaitUntil(next_deadline));
        }
    }
}

impl StudioApp {
    fn handle_resize(&mut self, width: u32, height: u32) {
        if let Some(gpu) = &mut self.gpu
            && width > 0
            && height > 0
        {
            gpu.surface_config.width = width;
            gpu.surface_config.height = height;
            gpu.surface.configure(&gpu.device, &gpu.surface_config);
            gpu.driver.resize(width, height);
        }
    }

    fn render_frame(&mut self) {
        let dt_s = next_clamped_dt(&mut self.last_frame);
        let events = std::mem::take(&mut self.pending_events);
        let Some(gpu) = &mut self.gpu else {
            return;
        };
        let (wgpu::CurrentSurfaceTexture::Success(tex)
        | wgpu::CurrentSurfaceTexture::Suboptimal(tex)) = gpu.surface.get_current_texture()
        else {
            return;
        };
        let view = tex
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        if let Err(err) = gpu
            .driver
            .render_to_surface(&self.actor, &view, &events, dt_s)
        {
            tracing::warn!(error = %err, "studio_surface_render_failed");
        }
        if let Ok(guard) = self.actor.lock() {
            let loc = gpu.driver.localizer();
            gpu.a11y
                .update_if_active(|| build_actor_accesskit_update(&guard, loc));
        }
        gpu.queue.present(tex);
    }
}

fn init_window_gpu(
    window: Arc<Window>,
    a11y: AccessKitAdapter,
    cfg: StudioConfig,
) -> Result<WindowGpu, String> {
    let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(Box::new(
        Arc::clone(&window),
    )));
    let surface = inst
        .create_surface(Arc::clone(&window))
        .map_err(|e| format!("studio surface: {e}"))?;
    let acquired = acquire_gpu_device_blocking(&inst, Some(&surface)).map_err(|e| e.to_string())?;
    let size = window.inner_size();
    let surface_config = build_surface_config(
        &surface,
        &acquired.adapter,
        size.width.max(cfg.width),
        size.height.max(cfg.height),
    );
    surface.configure(&acquired.device, &surface_config);
    let device = Arc::new(acquired.device);
    let queue = Arc::new(acquired.queue);
    let driver = StudioFrameDriver::from_shared_gpu(
        Arc::clone(&device),
        Arc::clone(&queue),
        surface_config.format,
        StudioConfig {
            width: surface_config.width,
            height: surface_config.height,
            locale: cfg.locale,
        },
    )?;
    Ok(WindowGpu {
        window,
        a11y,
        surface,
        surface_config,
        device,
        queue,
        driver,
    })
}

fn next_clamped_dt(last: &mut Instant) -> f32 {
    let elapsed = last.elapsed();
    *last = Instant::now();
    elapsed.as_secs_f32().clamp(0.001, 0.05)
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::next_clamped_dt;

    #[test]
    fn clamps_studio_frame_dt() {
        let mut t = Instant::now();
        assert!((0.001..=0.05).contains(&next_clamped_dt(&mut t)));
    }
}
