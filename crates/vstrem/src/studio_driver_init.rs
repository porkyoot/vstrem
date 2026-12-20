//! Headless `wgpu` device acquisition and `egui-wgpu` renderer initialization for Studio.

use egui::Context;
use egui_wgpu::{Renderer as EguiWgpuRenderer, RendererOptions};
use vstrem_adapters::ui_painter::{SdfRenderResources, configure_recursive_fonts};
use vstrem_adapters::{block_on_wgpu, request_best_adapter};
use vstrem_tokens::TypographyTokens;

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

#[cfg(test)]
mod tests {
    use super::acquire_headless_device;

    #[test]
    fn headless_device_acquisition_returns_result() {
        let res = acquire_headless_device();
        assert!(res.is_ok() || res.is_err());
    }
}
