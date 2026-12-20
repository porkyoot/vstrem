//! Decoupled `StudioFrameDriver` shared by the live `winit` window and headless E2E tests.

use std::sync::{Arc, Mutex};

use egui::{Context, PlatformOutput};
use egui_wgpu::Renderer as EguiWgpuRenderer;
use vstrem_adapters::ui_painter::{FluentLocalizer, UiLocale};
use vstrem_adapters::{
    LoadedVrmAsset, OffscreenTargets, RenderedFrame, create_offscreen_targets,
    readback_offscreen_rgba,
};
use vstrem_ui_layout::SolvedLayout;

use crate::actor::HeadlessActor;
use crate::studio_driver_init::{acquire_headless_device, init_studio_egui};
pub use crate::studio_driver_pass::StudioFrameResult;
use crate::studio_driver_pass::{
    EguiPassHost, EguiPassScene, FrameIngestCfg, UiPaintCtx, UiPassOutput, ingest_studio_events,
    run_ui_paint_pass, submit_studio_egui_pass,
};
use crate::studio_gpu::{StudioConfig, StudioDualTargets, VrmPassParams};
use crate::studio_input::{StudioInputController, StudioInputEvent};
use crate::studio_screen::load_studio_tokens;

const HEADLESS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// Modular Studio frame driver sharing one `wgpu::Device` / `Queue` across 3D VRM & `egui-wgpu`.
pub struct StudioFrameDriver {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    egui_ctx: Context,
    egui_wgpu: EguiWgpuRenderer,
    dual: StudioDualTargets,
    headless_target: Option<OffscreenTargets>,
    palettes: vstrem_tokens::PaletteTokens,
    dims: vstrem_tokens::M3eDimensions,
    localizer: FluentLocalizer,
    input: StudioInputController,
    size: (u32, u32),
}

impl StudioFrameDriver {
    /// Initializes a headless offscreen `StudioFrameDriver`.
    ///
    /// # Errors
    ///
    /// Returns an error string if tokens or headless `wgpu` initialization fails.
    pub fn new_headless(width: u32, height: u32) -> Result<Self, String> {
        let (device, queue) = acquire_headless_device()?;
        let cfg = StudioConfig { width, height };
        let mut driver =
            Self::from_shared_gpu(Arc::new(device), Arc::new(queue), HEADLESS_FORMAT, cfg)?;
        driver.headless_target = Some(create_offscreen_targets(&driver.device, width, height));
        Ok(driver)
    }

    /// Creates a `StudioFrameDriver` from an existing shared `wgpu::Device` / `Queue` (`winit`).
    ///
    /// # Errors
    ///
    /// Returns an error string if embedded Studio tokens fail to load.
    pub fn from_shared_gpu(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        surface_format: wgpu::TextureFormat,
        cfg: StudioConfig,
    ) -> Result<Self, String> {
        let (palettes, dims) = load_studio_tokens()?;
        let (egui_ctx, mut egui_wgpu) = init_studio_egui(&device, surface_format, &dims.typography);
        let dual =
            StudioDualTargets::new(Arc::clone(&device), Arc::clone(&queue), &mut egui_wgpu, cfg);
        Ok(Self {
            device,
            queue,
            egui_ctx,
            egui_wgpu,
            dual,
            headless_target: None,
            palettes,
            dims,
            localizer: FluentLocalizer::load(UiLocale::FrFr),
            input: StudioInputController::new(),
            size: (cfg.width.max(1), cfg.height.max(1)),
        })
    }

    /// Uploads a [`LoadedVrmAsset`] directly into the shared 3D `VrmRenderer`.
    pub fn load_avatar(&mut self, asset: LoadedVrmAsset) {
        self.dual.load_avatar(asset);
    }

    /// Returns `true` when `PipeWire` video output is actively streaming.
    #[must_use]
    pub const fn pipewire_active(&self) -> bool {
        self.dual.pipewire_active()
    }

    /// Updates canvas dimensions (recreating the headless target when active).
    pub fn resize(&mut self, width: u32, height: u32) {
        let (w, h) = (width.max(1), height.max(1));
        self.size = (w, h);
        if self.headless_target.is_some() {
            self.headless_target = Some(create_offscreen_targets(&self.device, w, h));
        }
    }

    /// Advances simulation, feeds synthetic mouse/keyboard events, renders both 3D passes and
    /// the full 14-screen UI, and reads back the composite RGBA8 buffer.
    ///
    /// # Errors
    ///
    /// Returns an error string if layout solving or GPU readback fails.
    pub fn step_headless(
        &mut self,
        actor: &mut HeadlessActor,
        events: &[StudioInputEvent],
        dt_s: f32,
    ) -> Result<StudioFrameResult, String> {
        if dt_s > 0.0 {
            actor.tick(dt_s);
        }
        let ui_out = run_studio_frame(self, actor, events, dt_s)?;
        let err = || "headless target not initialized".to_owned();
        let view = self
            .headless_target
            .as_ref()
            .ok_or_else(err)?
            .color_tex
            .create_view(&wgpu::TextureViewDescriptor::default());
        let (solved, _) = present_studio_pass(self, &view, ui_out);
        let target = self.headless_target.as_ref().ok_or_else(err)?;
        let f = readback_offscreen_rgba(&self.device, &self.queue, target)
            .map_err(|e| e.to_string())?;
        Ok(StudioFrameResult {
            solved,
            rgba: f.rgba,
            width: f.width,
            height: f.height,
        })
    }

    /// Renders one frame onto a live `winit` swapchain `TextureView`.
    ///
    /// # Errors
    ///
    /// Returns an error string if actor lock or layout solving fails.
    pub fn render_to_surface(
        &mut self,
        actor: &Arc<Mutex<HeadlessActor>>,
        view: &wgpu::TextureView,
        events: &[StudioInputEvent],
        dt_s: f32,
    ) -> Result<PlatformOutput, String> {
        let mut guard = actor
            .lock()
            .map_err(|_| "actor mutex poisoned".to_owned())?;
        let ui_out = run_studio_frame(self, &mut guard, events, dt_s)?;
        drop(guard);
        let (_, plat) = present_studio_pass(self, view, ui_out);
        Ok(plat)
    }

    /// Reads back the transparent `LiveTarget` RGBA8 buffer directly (for E2E verification).
    ///
    /// # Errors
    ///
    /// Returns an error string if GPU readback fails.
    pub fn readback_live_target(&self) -> Result<RenderedFrame, String> {
        self.dual.readback_live()
    }
}

fn present_studio_pass(
    driver: &mut StudioFrameDriver,
    view: &wgpu::TextureView,
    mut ui_out: UiPassOutput,
) -> (SolvedLayout, PlatformOutput) {
    let plat = std::mem::take(&mut ui_out.output.platform_output);
    let mut host = EguiPassHost {
        device: &driver.device,
        queue: &driver.queue,
        egui_ctx: &driver.egui_ctx,
        egui_wgpu: &mut driver.egui_wgpu,
        size: driver.size,
    };
    let scene = EguiPassScene {
        view,
        root: &ui_out.root,
        theme: &ui_out.theme,
    };
    submit_studio_egui_pass(&mut host, &scene, ui_out.output);
    (ui_out.solved, plat)
}

fn run_studio_frame(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    events: &[StudioInputEvent],
    dt_s: f32,
) -> Result<UiPassOutput, String> {
    let cfg = FrameIngestCfg {
        dims: &driver.dims,
        size: driver.size,
        dt_s,
    };
    let raw = ingest_studio_events(&mut driver.input, actor, events, &cfg)?;
    let live = actor.store().live().clone();
    let staged = actor.store().staged().clone();
    let route = actor.store().shell().route;
    let textures = driver.dual.render_passes(VrmPassParams {
        live: &live,
        staged: &staged,
        route,
        new_vrm: actor.take_pending_vrm(),
        dt_s,
    });
    let paint_ctx = UiPaintCtx {
        palettes: &driver.palettes,
        dims: &driver.dims,
        localizer: &driver.localizer,
        textures,
        size: driver.size,
    };
    run_ui_paint_pass(&driver.egui_ctx, raw, actor, &paint_ctx)
}

#[cfg(test)]
mod tests {
    use super::StudioFrameDriver;
    use crate::actor::HeadlessActor;

    #[test]
    fn headless_driver_renders_and_resizes_cleanly() -> Result<(), String> {
        let Ok(mut driver) = StudioFrameDriver::new_headless(640, 400) else {
            return Ok(());
        };
        let mut actor = HeadlessActor::new(None);
        let res = driver.step_headless(&mut actor, &[], 0.016)?;
        assert_eq!((res.width, res.height), (640, 400));
        driver.resize(320, 200);
        assert_eq!(driver.step_headless(&mut actor, &[], 0.016)?.width, 320);
        Ok(())
    }
}
