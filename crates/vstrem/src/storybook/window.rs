//! Interactive `winit` application event loop for `vstrem storybook`.

use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use super::cli::StorybookArgs;
use super::gpu::{StorybookGpu, init_storybook_gpu, render_storybook_frame};
use super::session::StorybookSession;

const DEFAULT_WIDTH: u32 = 1440;
const DEFAULT_HEIGHT: u32 = 900;

struct StorybookApp {
    session: StorybookSession,
    gpu: Option<StorybookGpu>,
    last_frame: Instant,
}

fn clamp_frame_dt(last: Instant) -> f32 {
    let elapsed = last.elapsed();
    elapsed.as_secs_f32().clamp(0.001, 0.05)
}

/// Launches the interactive native `winit` + `egui-wgpu` Storybook explorer window.
///
/// # Errors
///
/// Returns an error string if embedded tokens, `winit`, or `wgpu` initialization fails.
pub fn run_storybook_window(args: &StorybookArgs) -> Result<(), String> {
    let mut session = StorybookSession::new(
        args.theme_mode(),
        args.ui_locale(),
        args.view.xray,
        args.filter.as_deref(),
    )?;
    session.set_app_sandbox(args.app_sandbox);
    let event_loop = EventLoop::new().map_err(|e| format!("storybook event loop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = StorybookApp {
        session,
        gpu: None,
        last_frame: Instant::now(),
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("storybook run_app: {e}"))
}

impl ApplicationHandler for StorybookApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("vstrem storybook")
            .with_inner_size(LogicalSize::new(DEFAULT_WIDTH, DEFAULT_HEIGHT));
        let Ok(window) = event_loop.create_window(attrs).map(Arc::new) else {
            event_loop.exit();
            return;
        };
        match init_storybook_gpu(window, &self.session) {
            Ok(gpu) => self.gpu = Some(gpu),
            Err(err) => {
                tracing::error!(error = %err, "storybook_gpu_init_failed");
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let Some(gpu) = &mut self.gpu {
            let response = gpu.bundle.egui_winit.on_window_event(&gpu.window, &event);
            if response.repaint {
                gpu.window.request_redraw();
            }
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.bundle.config.width = size.width;
                    gpu.bundle.config.height = size.height;
                    gpu.bundle
                        .surface
                        .configure(&gpu.bundle.device, &gpu.bundle.config);
                }
            }
            WindowEvent::RedrawRequested => {
                let dt = clamp_frame_dt(self.last_frame);
                self.last_frame = Instant::now();
                self.session.advance_frame(dt);
                if let Some(gpu) = &mut self.gpu {
                    render_storybook_frame(gpu, &mut self.session);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.session.needs_redraw()
            && let Some(gpu) = &self.gpu
        {
            gpu.window.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::{DEFAULT_HEIGHT, DEFAULT_WIDTH, clamp_frame_dt};

    #[test]
    fn clamps_frame_dt_within_safe_bounds() {
        let dt = clamp_frame_dt(Instant::now());
        assert!((0.001..=0.05).contains(&dt));
        assert_eq!((DEFAULT_WIDTH, DEFAULT_HEIGHT), (1440, 900));
    }
}
