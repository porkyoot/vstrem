//! Full 14-screen M3E Studio `winit` + `egui-wgpu` + `VrmRenderer` application loop.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use vstrem_adapters::ui_painter::{self, FluentLocalizer};
use vstrem_domain::AppEvent;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::actor::HeadlessActor;
pub use crate::studio_gpu::StudioConfig;
use crate::studio_gpu::{self, StudioGpu, VrmPassParams};
use crate::studio_screen::{build_live_studio_tree, load_studio_tokens};

struct StudioFrameSnapshot {
    live: vstrem_domain::AppState,
    staged: vstrem_domain::AppState,
    shell: vstrem_domain::RailShellState,
    new_vrm: Option<vstrem_adapters::LoadedVrmAsset>,
    root: vstrem_ui_layout::LayoutNode,
}

struct StudioApp {
    config: StudioConfig,
    actor: Arc<Mutex<HeadlessActor>>,
    _event_tx: tokio::sync::mpsc::Sender<AppEvent>,
    palettes: vstrem_tokens::PaletteTokens,
    dims: vstrem_tokens::M3eDimensions,
    localizer: FluentLocalizer,
    gpu: Option<StudioGpu>,
    last_frame: Instant,
}

/// Launches the full 14-screen M3E Studio window backed by `HeadlessActor` & `VrmRenderer`.
///
/// # Errors
///
/// Returns an error string if tokens, `winit`, or `wgpu` initialization fails.
pub fn run_studio_window(
    config: StudioConfig,
    actor: Arc<Mutex<HeadlessActor>>,
    event_tx: tokio::sync::mpsc::Sender<AppEvent>,
) -> Result<(), String> {
    let (palettes, dims) = load_studio_tokens()?;
    let event_loop = EventLoop::new().map_err(|e| format!("studio event loop: {e}"))?;
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
    let mut app = StudioApp {
        config,
        actor,
        _event_tx: event_tx,
        palettes,
        dims,
        localizer: FluentLocalizer::load(vstrem_adapters::ui_painter::UiLocale::FrFr),
        gpu: None,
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
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.config.width,
                self.config.height,
            ));
        let Ok(win) = event_loop.create_window(attrs) else {
            event_loop.exit();
            return;
        };
        let gpu = match studio_gpu::init_studio_gpu(Arc::new(win), &self.config, &self.dims) {
            Ok(g) => g,
            Err(err) => {
                tracing::error!(error = %err, "studio_gpu_init_failed");
                event_loop.exit();
                return;
            }
        };
        if let Ok(mut guard) = self.actor.lock() {
            guard.set_pipewire_active(gpu.pipewire_sink.is_active());
        }
        self.gpu = Some(gpu);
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
            WindowEvent::RedrawRequested => self.render_studio_frame(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
}

impl StudioApp {
    fn snapshot_actor_frame(&self) -> Option<StudioFrameSnapshot> {
        let mut guard = self.actor.lock().ok()?;
        let (_, metrics) = guard.telemetry();
        let store = guard.store();
        let live = store.live().clone();
        let staged = store.staged().clone();
        let shell = *store.shell();
        let fps_u32 = vstrem_tokens::f32_to_u32_round_clamped(metrics.fps, u32::from(u16::MAX));
        let fps_u16 = u16::try_from(fps_u32).unwrap_or(u16::MAX);
        let props = vstrem_ui_layout::templates::StudioViewProps::from_app_state(
            &live,
            &staged,
            &shell,
            store.staged_diff_count(),
        )
        .with_fps(fps_u16);
        let root = build_live_studio_tree(&guard, &props);
        Some(StudioFrameSnapshot {
            live,
            staged,
            shell,
            new_vrm: guard.take_pending_vrm(),
            root,
        })
    }

    fn render_studio_frame(&mut self) {
        let dt_s = next_clamped_dt(&mut self.last_frame);
        let Some(snap) = self.snapshot_actor_frame() else {
            return;
        };
        let Some(gpu) = &mut self.gpu else {
            return;
        };
        let textures = studio_gpu::update_vrm_viewports(
            gpu,
            VrmPassParams {
                live: &snap.live,
                staged: &snap.staged,
                route: snap.shell.route,
                new_vrm: snap.new_vrm,
                dt_s,
            },
        );
        let cfg = &gpu.bundle.config;
        let Ok(solved) =
            vstrem_ui_layout::solve_layout(&snap.root, &self.dims, cfg.width, cfg.height)
        else {
            return;
        };
        let theme = vstrem_ui_theme::ResolvedTheme::resolve(
            snap.shell.theme_mode,
            &self.palettes,
            &self.dims,
        );
        let styled =
            vstrem_ui_theme::StyledTree::from_layout(&snap.root, theme.clone(), &self.dims);
        let raw_input = gpu.bundle.egui_winit.take_egui_input(&gpu.window);
        let mut captured = Vec::new();
        let output = gpu.bundle.egui_ctx.run_ui(raw_input, |ui| {
            let frame = ui_painter::PaintFrame {
                root: &snap.root,
                solved: &solved,
                styled: &styled,
                localizer: &self.localizer,
                viewport_textures: textures,
                switch_progress: None,
            };
            captured = ui_painter::paint_styled_region(ui, egui::Pos2::ZERO, &frame);
        });
        studio_gpu::present_studio_ui(gpu, &snap.root, &theme, output);
        dispatch_captured_events(&self.actor, &captured);
    }
}

fn dispatch_captured_events(
    actor: &Arc<Mutex<HeadlessActor>>,
    captured: &[ui_painter::UiInteractionEvent],
) {
    if !captured.is_empty()
        && let Ok(mut guard) = actor.lock()
    {
        drop(crate::studio_events::dispatch_studio_ui_events(
            guard.store_mut(),
            captured,
        ));
    }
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
        let dt = next_clamped_dt(&mut t);
        assert!((0.001..=0.05).contains(&dt));
    }
}
