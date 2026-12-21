//! Decoupled `StudioFrameDriver` shared by the live `winit` window and headless E2E tests.

use std::sync::{Arc, Mutex};

use egui::{Context, PlatformOutput};
use egui_wgpu::Renderer as EguiWgpuRenderer;
use vstrem_adapters::ui_painter::{FluentLocalizer, UiLocale};
use vstrem_adapters::{LoadedVrmAsset, OffscreenTargets, RenderedFrame, create_offscreen_targets};

use crate::actor::HeadlessActor;
use crate::camd_debug_client::StudioCamdFeed;
use crate::studio_driver_init::{
    acquire_headless_device, init_studio_egui, present_ui_pass, readback_headless_result,
    render_dual_vrm_passes,
};
pub use crate::studio_driver_pass::StudioFrameResult;
use crate::studio_driver_pass::{
    EguiPassHost, FrameIngestCfg, UiPaintCtx, UiPassOutput, ingest_studio_events, run_ui_paint_pass,
};
use crate::studio_gpu::{StudioConfig, StudioDualTargets};
use crate::studio_input::{StudioInputController, StudioInputEvent};
use crate::studio_screen::load_studio_tokens;

const HEADLESS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// Modular Studio frame driver sharing one `wgpu::Device` / `Queue` across 3D VRM & `egui-wgpu`.
pub struct StudioFrameDriver {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    egui_ctx: Context,
    egui_wgpu: EguiWgpuRenderer,
    pub(crate) dual: StudioDualTargets,
    headless_target: Option<OffscreenTargets>,
    palettes: vstrem_tokens::PaletteTokens,
    dims: vstrem_tokens::M3eDimensions,
    localizer: FluentLocalizer,
    input: StudioInputController,
    /// Live or injected `vstrem-camd` debug feed for `screen-06` (`Webcam` mode).
    pub camd_feed: StudioCamdFeed,
    size: (u32, u32),
}

/// Initializes a headless offscreen [`StudioFrameDriver`] caching `FluentLocalizer` for `locale`.
///
/// # Errors
///
/// Returns an error string if tokens or headless `wgpu` initialization fails.
pub fn new_headless_with_locale(
    width: u32,
    height: u32,
    locale: UiLocale,
) -> Result<StudioFrameDriver, String> {
    let (device, queue) = acquire_headless_device()?;
    let cfg = StudioConfig {
        width,
        height,
        locale,
    };
    let mut driver = StudioFrameDriver::from_shared_gpu(
        Arc::new(device),
        Arc::new(queue),
        HEADLESS_FORMAT,
        cfg,
    )?;
    driver.headless_target = Some(create_offscreen_targets(&driver.device, width, height));
    driver.camd_feed = StudioCamdFeed::new_headless();
    Ok(driver)
}

impl StudioFrameDriver {
    /// Initializes a headless offscreen `StudioFrameDriver` with default `fr-FR` locale.
    /// # Errors
    /// Returns an error string if tokens or headless `wgpu` initialization fails.
    pub fn new_headless(width: u32, height: u32) -> Result<Self, String> {
        new_headless_with_locale(width, height, UiLocale::FrFr)
    }

    /// Creates a `StudioFrameDriver` from an existing shared `wgpu::Device` / `Queue` (`winit`).
    /// # Errors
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
            localizer: FluentLocalizer::load(cfg.locale),
            input: StudioInputController::new(),
            camd_feed: StudioCamdFeed::new_live(),
            size: (cfg.width.max(1), cfg.height.max(1)),
        })
    }

    /// Returns the cached [`FluentLocalizer`] loaded at startup (zero per-frame `.ftl` parsing).
    #[must_use]
    pub const fn localizer(&self) -> &FluentLocalizer {
        &self.localizer
    }

    /// Uploads a [`LoadedVrmAsset`] directly into the shared 3D `VrmRenderer`.
    pub fn load_avatar(&mut self, asset: LoadedVrmAsset) {
        self.dual.load_avatar(asset);
    }
    /// Resolves the active 3D interactive gizmo world origin (`screen-04`, `07`, `12`).
    #[must_use]
    pub fn active_gizmo_origin(&self, actor: &HeadlessActor) -> Option<glam::Vec3> {
        self.dual
            .active_gizmo_origin(actor.store().shell().route, actor.store().staged())
    }
    /// Updates canvas dimensions (recreating the headless target when active).
    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = (width.max(1), height.max(1));
        if self.headless_target.is_some() {
            self.headless_target = Some(create_offscreen_targets(
                &self.device,
                self.size.0,
                self.size.1,
            ));
        }
    }

    /// Advances simulation, feeds synthetic mouse/keyboard events, renders both 3D passes and
    /// the full 14-screen UI, and reads back the composite RGBA8 buffer.
    /// # Errors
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
        let view = self
            .headless_target
            .as_ref()
            .ok_or_else(|| "headless target not initialized".to_owned())?
            .color_tex
            .create_view(&wgpu::TextureViewDescriptor::default());
        let (solved, _) = present_ui_pass(&mut make_egui_host(self), &view, ui_out);
        readback_headless_result(
            &self.device,
            &self.queue,
            self.headless_target.as_ref(),
            solved,
        )
    }

    /// Renders one frame onto a live `winit` swapchain `TextureView`.
    /// # Errors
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
        let (_, plat) = present_ui_pass(&mut make_egui_host(self), view, ui_out);
        Ok(plat)
    }

    /// Reads back the transparent `LiveTarget` RGBA8 buffer directly (for E2E verification).
    /// # Errors
    /// Returns an error string if GPU readback fails.
    pub fn readback_live_target(&self) -> Result<RenderedFrame, String> {
        self.dual.readback_live()
    }
    /// Reads back the transparent `StagedTarget` RGBA8 buffer directly (for E2E verification).
    /// # Errors
    /// Returns an error string if GPU readback fails.
    pub fn readback_staged_target(&self) -> Result<RenderedFrame, String> {
        self.dual.readback_staged()
    }
}

fn make_egui_host(d: &mut StudioFrameDriver) -> EguiPassHost<'_> {
    EguiPassHost {
        device: &d.device,
        queue: &d.queue,
        egui_ctx: &d.egui_ctx,
        egui_wgpu: &mut d.egui_wgpu,
        size: d.size,
    }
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
        gizmo_origin: driver.active_gizmo_origin(actor),
    };
    let raw = ingest_studio_events(&mut driver.input, actor, events, &cfg)?;
    let textures = render_dual_vrm_passes(&mut driver.dual, actor, dt_s);
    let camd_debug = driver.camd_feed.sync_for_actor(&driver.egui_ctx, actor);
    let ctx = UiPaintCtx {
        palettes: &driver.palettes,
        dims: &driver.dims,
        localizer: &driver.localizer,
        textures,
        camd_debug,
        size: driver.size,
    };
    run_ui_paint_pass(&driver.egui_ctx, raw, actor, &ctx)
}

#[cfg(test)]
mod tests {
    #[test]
    fn headless_driver_renders_and_resizes_cleanly() -> Result<(), String> {
        let Ok(mut d) = super::StudioFrameDriver::new_headless(640, 400) else {
            return Ok(());
        };
        let mut actor = crate::actor::HeadlessActor::new(None);
        assert_eq!(d.step_headless(&mut actor, &[], 0.016)?.width, 640);
        d.resize(320, 200);
        assert_eq!(d.step_headless(&mut actor, &[], 0.016)?.width, 320);
        Ok(())
    }
}
