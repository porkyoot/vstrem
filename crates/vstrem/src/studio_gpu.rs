//! `wgpu` + `egui-wgpu` + `VrmRenderer` + `PipeWireVideoSink` host for `vstrem --studio`.

use std::sync::Arc;

use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use vstrem_adapters::ui_painter::ViewportTextures;
use vstrem_adapters::{
    LoadedVrmAsset, PipeWireConfig, PipeWireVideoSink, RenderConfig, VrmRenderer, block_on_wgpu,
};
use vstrem_domain::{AppState, StudioRoute};
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::LayoutNode;
use vstrem_ui_theme::ResolvedTheme;
use winit::window::Window;

use crate::egui_wgpu_init::{EguiWgpuBundle, init_egui_wgpu_bundle};
use crate::egui_wgpu_present::{PresentFrame, present_egui_frame};

/// Configuration for the full 14-screen M3E Studio window (`--studio`).
#[derive(Debug, Clone)]
pub struct StudioConfig {
    /// Window and offscreen render width in pixels.
    pub width: u32,
    /// Window and offscreen render height in pixels.
    pub height: u32,
}

/// Combined `egui-wgpu` UI surface, `VrmRenderer` offscreen engine, and `PipeWire` sink.
pub struct StudioGpu {
    pub window: Arc<Window>,
    pub bundle: EguiWgpuBundle,
    pub vrm_renderer: VrmRenderer,
    pub pipewire_sink: PipeWireVideoSink,
    pub live_tex: Option<TextureHandle>,
    pub staged_tex: Option<TextureHandle>,
}

/// Borrowed inputs for [`update_vrm_viewports`].
pub struct VrmPassParams<'a> {
    /// Authoritative `live` state (`PipeWire` + `LivePiP`).
    pub live: &'a AppState,
    /// Sandbox `staged` state (`StageViewportSlot` on staging views).
    pub staged: &'a AppState,
    /// Active 2-level Studio route.
    pub route: StudioRoute,
    /// Newly loaded VRM asset waiting for GPU upload, if any.
    pub new_vrm: Option<LoadedVrmAsset>,
    /// Elapsed frame delta in seconds.
    pub dt_s: f32,
}

#[derive(Clone, Copy)]
struct RgbaUpload<'a> {
    name: &'static str,
    width: u32,
    height: u32,
    rgba: &'a [u8],
}

/// Initializes the Studio `egui-wgpu` surface, `VrmRenderer`, and `PipeWireVideoSink`.
///
/// # Errors
///
/// Returns an error string if GPU device or surface initialization fails.
pub fn init_studio_gpu(
    window: Arc<Window>,
    cfg: &StudioConfig,
    dims: &M3eDimensions,
) -> Result<StudioGpu, String> {
    let bundle = init_egui_wgpu_bundle(&window, &dims.typography)?;
    let vrm_renderer = block_on_wgpu(VrmRenderer::new_headless(RenderConfig {
        width: cfg.width,
        height: cfg.height,
    }))
    .map_err(|e| format!("studio vrm renderer: {e}"))?
    .map_err(|e| format!("studio vrm renderer: {e}"))?;
    let pipewire_sink = PipeWireVideoSink::open(PipeWireConfig {
        width: cfg.width,
        height: cfg.height,
        ..PipeWireConfig::default()
    });
    Ok(StudioGpu {
        window,
        bundle,
        vrm_renderer,
        pipewire_sink,
        live_tex: None,
        staged_tex: None,
    })
}

fn should_render_staged_pass(route: StudioRoute) -> bool {
    !route.is_direct_live() && route != StudioRoute::SystemTelemetryTui
}

/// Renders the `live` VRM pass (always fed to `PipeWire` + `LivePiP`) and optional `staged` pass.
pub fn update_vrm_viewports(gpu: &mut StudioGpu, params: VrmPassParams<'_>) -> ViewportTextures {
    if let Some(asset) = params.new_vrm {
        gpu.vrm_renderer.load_avatar(asset);
    }
    render_live_vrm_pass(gpu, params.live, params.dt_s);
    let main_id = if should_render_staged_pass(params.route) {
        render_staged_vrm_pass(gpu, params.staged, params.dt_s);
        gpu.staged_tex.as_ref().map(TextureHandle::id)
    } else {
        gpu.live_tex.as_ref().map(TextureHandle::id)
    };
    ViewportTextures {
        main: main_id,
        live_pip: gpu.live_tex.as_ref().map(TextureHandle::id),
    }
}

fn render_live_vrm_pass(gpu: &mut StudioGpu, live: &AppState, dt_s: f32) {
    let Ok(frame) = gpu.vrm_renderer.render_and_readback(live, dt_s) else {
        return;
    };
    if gpu.pipewire_sink.is_active()
        && let Err(err) =
            gpu.pipewire_sink
                .submit_rgba_frame(frame.width, frame.height, &frame.rgba)
    {
        tracing::warn!(error = %err, "studio_pipewire_submit_failed");
    }
    upload_rgba_texture(
        &gpu.bundle.egui_ctx,
        &mut gpu.live_tex,
        RgbaUpload {
            name: "vstrem_live_vrm",
            width: frame.width,
            height: frame.height,
            rgba: &frame.rgba,
        },
    );
}

fn render_staged_vrm_pass(gpu: &mut StudioGpu, staged: &AppState, dt_s: f32) {
    if let Ok(frame) = gpu.vrm_renderer.render_and_readback(staged, dt_s) {
        upload_rgba_texture(
            &gpu.bundle.egui_ctx,
            &mut gpu.staged_tex,
            RgbaUpload {
                name: "vstrem_staged_vrm",
                width: frame.width,
                height: frame.height,
                rgba: &frame.rgba,
            },
        );
    }
}

fn upload_rgba_texture(ctx: &Context, slot: &mut Option<TextureHandle>, upload: RgbaUpload<'_>) {
    let img = ColorImage::from_rgba_unmultiplied(
        [upload.width as usize, upload.height as usize],
        upload.rgba,
    );
    if let Some(handle) = slot {
        handle.set(img, TextureOptions::LINEAR);
    } else {
        *slot = Some(ctx.load_texture(upload.name, img, TextureOptions::LINEAR));
    }
}

/// Presents the tessellated `egui` + SDF UI frame onto the `wgpu` window surface.
pub fn present_studio_ui(
    gpu: &mut StudioGpu,
    root: &LayoutNode,
    theme: &ResolvedTheme,
    output: egui::FullOutput,
) {
    present_egui_frame(
        &mut gpu.bundle,
        PresentFrame {
            window: &gpu.window,
            root,
            theme,
            output,
        },
    );
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{NavDestination, StudioRoute};

    use super::should_render_staged_pass;

    #[test]
    fn staged_pass_skips_live_and_system_tui_routes() {
        assert!(!should_render_staged_pass(StudioRoute::LiveStudio));
        assert!(!should_render_staged_pass(StudioRoute::SystemTelemetryTui));
        assert!(should_render_staged_pass(StudioRoute::default_for(
            NavDestination::Avatar
        )));
        assert!(should_render_staged_pass(StudioRoute::default_for(
            NavDestination::Face
        )));
        assert!(should_render_staged_pass(StudioRoute::default_for(
            NavDestination::Ambiance
        )));
        assert!(should_render_staged_pass(StudioRoute::default_for(
            NavDestination::PropsFx
        )));
    }
}
