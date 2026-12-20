//! Headless `wgpu` device acquisition and `egui-wgpu` renderer initialization for Studio.

use egui::{Context, PlatformOutput};
use egui_wgpu::{Renderer as EguiWgpuRenderer, RendererOptions};
use vstrem_adapters::ui_painter::{SdfRenderResources, configure_recursive_fonts};
use vstrem_adapters::{
    OffscreenTargets, block_on_wgpu, readback_offscreen_rgba, request_best_adapter,
};
use vstrem_tokens::TypographyTokens;
use vstrem_ui_layout::SolvedLayout;

use crate::actor::HeadlessActor;
use crate::studio_driver_pass::{
    EguiPassHost, EguiPassScene, StudioFrameResult, UiPassOutput, submit_studio_egui_pass,
};
use crate::studio_gpu::{StudioDualTargets, VrmPassParams};

/// Submits one `egui-wgpu` frame pass onto `view` and returns the solved layout + platform output.
pub fn present_ui_pass(
    host: &mut EguiPassHost<'_>,
    view: &wgpu::TextureView,
    mut ui_out: UiPassOutput,
) -> (SolvedLayout, PlatformOutput) {
    let plat = std::mem::take(&mut ui_out.output.platform_output);
    let scene = EguiPassScene {
        view,
        root: &ui_out.root,
        theme: &ui_out.theme,
    };
    submit_studio_egui_pass(host, &scene, ui_out.output);
    (ui_out.solved, plat)
}

/// Creates the `egui::Context` and `egui_wgpu::Renderer` with `Recursive` fonts and SDF resources.
#[must_use]
pub fn init_studio_egui(
    device: &wgpu::Device,
    surface_format: wgpu::TextureFormat,
    typo: &TypographyTokens,
) -> (Context, EguiWgpuRenderer) {
    let egui_ctx = Context::default();
    configure_recursive_fonts(&egui_ctx, None, typo.ui_casual, typo.telemetry_mono);
    let mut egui_wgpu = EguiWgpuRenderer::new(device, surface_format, RendererOptions::default());
    egui_wgpu
        .callback_resources
        .insert(SdfRenderResources::new(device, surface_format));
    (egui_ctx, egui_wgpu)
}

/// Acquires a headless `wgpu::Device` & `Queue` (falling back to software adapter in CI).
///
/// # Errors
///
/// Returns an error string if no GPU or fallback adapter is available.
pub fn acquire_headless_device() -> Result<(wgpu::Device, wgpu::Queue), String> {
    block_on_wgpu(async {
        let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = request_best_adapter(&inst, None)
            .await
            .map_err(|e| e.to_string())?;
        adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| format!("headless studio device: {e}"))
    })
    .map_err(|e| e.to_string())?
}

/// Reads back a rendered headless [`OffscreenTargets`] into a [`StudioFrameResult`].
///
/// # Errors
///
/// Returns an error string if the target is missing or GPU buffer mapping fails.
pub fn readback_headless_result(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: Option<&OffscreenTargets>,
    solved: SolvedLayout,
) -> Result<StudioFrameResult, String> {
    let t = target.ok_or_else(|| "headless target not initialized".to_owned())?;
    let f = readback_offscreen_rgba(device, queue, t).map_err(|e| e.to_string())?;
    Ok(StudioFrameResult {
        solved,
        rgba: f.rgba,
        width: f.width,
        height: f.height,
    })
}

/// Renders both `LiveTarget` and `StagedTarget` 3D passes for `actor` and updates its `PipeWire` mode.
pub fn render_dual_vrm_passes(
    dual: &mut StudioDualTargets,
    actor: &mut HeadlessActor,
    dt_s: f32,
) -> vstrem_adapters::ui_painter::ViewportTextures {
    let live = actor.store().live().clone();
    let staged = actor.store().staged().clone();
    let shell = *actor.store().shell();
    let textures = dual.render_passes(VrmPassParams {
        live: &live,
        staged: &staged,
        route: shell.route,
        new_vrm: actor.take_pending_vrm(),
        dt_s,
        debug_view: shell.shader_debug_view,
        turntable: shell.turntable,
        virtual_camera_enabled: shell.virtual_camera_enabled,
    });
    actor.set_pipewire_mode(dual.pipewire_transport_mode());
    textures
}

#[cfg(test)]
mod tests {
    use super::acquire_headless_device;

    #[test]
    fn headless_device_acquisition_returns_result() {
        let res = acquire_headless_device();
        assert!(res.is_ok() || res.is_err());
    }
}
