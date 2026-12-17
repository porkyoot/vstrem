//! Minimal raw `winit` `--preview-window` blitting the live `wgpu` VRM offscreen framebuffer.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use tokio::sync::mpsc;
use vstrem_domain::AppEvent;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::actor::HeadlessActor;
pub use crate::preview_gpu::PreviewConfig;
use crate::preview_gpu::{PreviewGpuState, init_preview_gpu, render_and_present};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragMode {
    None,
    Orbit,
    Pan,
}

struct PreviewApp {
    config: PreviewConfig,
    actor: Arc<Mutex<HeadlessActor>>,
    event_tx: mpsc::Sender<AppEvent>,
    gpu: Option<PreviewGpuState>,
    drag_mode: DragMode,
    last_cursor: Option<(f64, f64)>,
    last_frame: Instant,
}

/// Runs the minimal raw `winit` preview window on the main thread, blitting the live `wgpu`
/// VRM framebuffer and forwarding basic mouse-drag orbit / scroll zoom events.
///
/// # Errors
///
/// Returns an error string if the `winit` event loop cannot be created or executed.
pub fn run_preview_window(
    config: PreviewConfig,
    actor: Arc<Mutex<HeadlessActor>>,
    event_tx: mpsc::Sender<AppEvent>,
) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| format!("winit event loop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = PreviewApp {
        config,
        actor,
        event_tx,
        gpu: None,
        drag_mode: DragMode::None,
        last_cursor: None,
        last_frame: Instant::now(),
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("winit run_app: {e}"))
}

impl ApplicationHandler for PreviewApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("vstrem — Stage 1 VRM Preview")
            .with_inner_size(LogicalSize::new(self.config.width, self.config.height));
        let Ok(window) = event_loop.create_window(attrs).map(Arc::new) else {
            tracing::error!("preview_window_create_failed");
            event_loop.exit();
            return;
        };
        match init_preview_gpu(Arc::clone(&window), &self.config) {
            Ok(gpu) => {
                if let Ok(mut guard) = self.actor.lock() {
                    guard.set_pipewire_active(gpu.pipewire_sink.is_active());
                }
                self.gpu = Some(gpu);
            }
            Err(err) => {
                tracing::error!(error = %err, "preview_gpu_init_failed");
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.handle_resize(size.width, size.height),
            WindowEvent::KeyboardInput { event, .. } => self.handle_key(&event),
            WindowEvent::MouseInput { state, button, .. } => {
                self.handle_mouse_button(button, state);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.handle_cursor(position.x, position.y);
            }
            WindowEvent::MouseWheel { delta, .. } => self.handle_scroll(delta),
            WindowEvent::RedrawRequested => self.render_preview_frame(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
}

impl PreviewApp {
    fn handle_key(&mut self, event: &KeyEvent) {
        if event.state != ElementState::Pressed || event.repeat {
            return;
        }
        let Some(gpu) = &mut self.gpu else {
            return;
        };
        let title = match event.physical_key {
            PhysicalKey::Code(KeyCode::KeyC) => gpu.face_cam.cycle_camera(),
            PhysicalKey::Code(KeyCode::KeyV) => gpu.face_cam.toggle_visible(),
            PhysicalKey::Code(KeyCode::KeyR) => gpu.face_cam.rescan_cameras(),
            _ => return,
        };
        gpu.window.set_title(&title);
    }

    fn handle_resize(&mut self, width: u32, height: u32) {
        if let Some(gpu) = &mut self.gpu
            && width > 0
            && height > 0
        {
            gpu.surface_config.width = width;
            gpu.surface_config.height = height;
            gpu.surface
                .configure(gpu.renderer.device(), &gpu.surface_config);
        }
    }

    fn handle_mouse_button(&mut self, button: MouseButton, state: ElementState) {
        let mode = match button {
            MouseButton::Left => DragMode::Orbit,
            MouseButton::Middle => DragMode::Pan,
            _ => return,
        };
        if state == ElementState::Pressed {
            self.drag_mode = mode;
        } else if self.drag_mode == mode {
            self.drag_mode = DragMode::None;
            self.last_cursor = None;
        }
    }

    fn handle_cursor(&mut self, x: f64, y: f64) {
        if self.drag_mode == DragMode::None {
            return;
        }
        if let Some((px, py)) = self.last_cursor {
            let dx = f64_delta_to_f32(x - px);
            let dy = f64_delta_to_f32(y - py);
            if let Some(ev) = drag_delta_to_event(self.drag_mode, dx, dy)
                && let Err(err) = self.event_tx.try_send(ev)
            {
                tracing::trace!(error = %err, "preview_drag_channel_full");
            }
        }
        self.last_cursor = Some((x, y));
    }

    fn handle_scroll(&self, delta: MouseScrollDelta) {
        let lines = match delta {
            MouseScrollDelta::LineDelta(_, y) => y,
            MouseScrollDelta::PixelDelta(pos) => f64_delta_to_f32(pos.y) * 0.02,
        };
        if let Err(err) = self.event_tx.try_send(AppEvent::CameraZoom(-lines * 0.15)) {
            tracing::trace!(error = %err, "preview_zoom_channel_full");
        }
    }

    fn render_preview_frame(&mut self) {
        let elapsed = self.last_frame.elapsed();
        let dt_s = elapsed.as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = Instant::now();

        let (state_snap, new_vrm) = {
            let Ok(mut guard) = self.actor.lock() else {
                return;
            };
            (guard.state().clone(), guard.take_pending_vrm())
        };
        if let Some(gpu) = &mut self.gpu {
            render_and_present(gpu, &state_snap, new_vrm, dt_s);
        }
    }
}

const fn drag_delta_to_event(mode: DragMode, dx: f32, dy: f32) -> Option<AppEvent> {
    match mode {
        DragMode::None => None,
        DragMode::Orbit => Some(AppEvent::CameraOrbit {
            delta_yaw: dx * 0.008,
            delta_pitch: dy * 0.008,
        }),
        DragMode::Pan => Some(AppEvent::CameraPan {
            delta_x: -dx * 0.003,
            delta_y: dy * 0.003,
        }),
    }
}

fn f64_delta_to_f32(delta: f64) -> f32 {
    if !delta.is_finite() {
        return 0.0;
    }
    format!("{:.3}", delta.clamp(-2000.0, 2000.0))
        .parse::<f32>()
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::AppEvent;

    use super::{DragMode, PreviewConfig, drag_delta_to_event, f64_delta_to_f32};

    #[test]
    fn preview_config_and_drag_events_work() {
        let cfg = PreviewConfig {
            width: 1280,
            height: 720,
            camera_device: None,
        };
        assert_eq!(cfg.width, 1280);
        assert!((f64_delta_to_f32(12.5) - 12.5).abs() < 1e-2);
        assert!((f64_delta_to_f32(f64::NAN) - 0.0).abs() < f32::EPSILON);
        assert!(drag_delta_to_event(DragMode::None, 10.0, 5.0).is_none());
        assert!(matches!(
            drag_delta_to_event(DragMode::Orbit, 10.0, 5.0),
            Some(AppEvent::CameraOrbit { .. })
        ));
        assert!(matches!(
            drag_delta_to_event(DragMode::Pan, 10.0, 5.0),
            Some(AppEvent::CameraPan { delta_x, delta_y }) if delta_x < 0.0 && delta_y > 0.0
        ));
    }
}
