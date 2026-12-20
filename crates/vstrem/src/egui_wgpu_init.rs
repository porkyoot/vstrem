//! Shared `egui-wgpu` surface and device initialization for Storybook and Studio.

use std::sync::Arc;

use egui::Context;
use egui_wgpu::wgpu::{
    self, Adapter, CompositeAlphaMode, Device, DeviceDescriptor, Instance, InstanceDescriptor,
    PresentMode, Queue, RequestAdapterOptions, Surface, SurfaceConfiguration, TextureFormat,
    TextureUsages,
};
use egui_wgpu::{Renderer, RendererOptions};
use egui_winit::State as EguiWinitState;
use vstrem_adapters::block_on_wgpu;
use vstrem_adapters::ui_painter::{SdfRenderResources, configure_recursive_fonts};
use vstrem_tokens::TypographyTokens;
use winit::window::Window;

/// Initialized `egui-wgpu` window surface and renderer bundle.
pub struct EguiWgpuBundle {
    pub surface: Surface<'static>,
    pub config: SurfaceConfiguration,
    pub device: Arc<Device>,
    pub queue: Arc<Queue>,
    pub egui_ctx: Context,
    pub egui_winit: EguiWinitState,
    pub egui_wgpu: Renderer,
}

struct AcquiredDevice {
    adapter: Adapter,
    device: Device,
    queue: Queue,
}

fn acquire_device(
    instance: &Instance,
    surface: &Surface<'static>,
) -> Result<AcquiredDevice, String> {
    block_on_wgpu(async {
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(surface),
                ..RequestAdapterOptions::default()
            })
            .await
            .map_err(|e| format!("egui-wgpu adapter: {e}"))?;
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor::default())
            .await
            .map_err(|e| format!("egui-wgpu device: {e}"))?;
        Ok(AcquiredDevice {
            adapter,
            device,
            queue,
        })
    })
    .map_err(|e| e.to_string())?
}

fn build_surface_cfg(
    surface: &Surface<'static>,
    adapter: &Adapter,
    width: u32,
    height: u32,
) -> SurfaceConfiguration {
    let caps = surface.get_capabilities(adapter);
    SurfaceConfiguration {
        usage: TextureUsages::RENDER_ATTACHMENT,
        format: caps
            .formats
            .first()
            .copied()
            .unwrap_or(TextureFormat::Bgra8UnormSrgb),
        width: width.max(1),
        height: height.max(1),
        present_mode: PresentMode::Fifo,
        alpha_mode: caps
            .alpha_modes
            .first()
            .copied()
            .unwrap_or(CompositeAlphaMode::Auto),
        view_formats: Vec::new(),
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::default(),
    }
}

/// Initializes an `egui-wgpu` surface, device, SDF callback resources, and Recursive fonts.
///
/// # Errors
///
/// Returns an error string if surface or GPU device creation fails.
pub fn init_egui_wgpu_bundle(
    window: &Arc<Window>,
    typo: &TypographyTokens,
) -> Result<EguiWgpuBundle, String> {
    let instance = Instance::new(InstanceDescriptor::new_with_display_handle(Box::new(
        Arc::clone(window),
    )));
    let surface = instance
        .create_surface(Arc::clone(window))
        .map_err(|e| format!("egui-wgpu surface: {e}"))?;
    let acquired = acquire_device(&instance, &surface)?;
    let size = window.inner_size();
    let config = build_surface_cfg(&surface, &acquired.adapter, size.width, size.height);
    surface.configure(&acquired.device, &config);
    let egui_ctx = Context::default();
    configure_recursive_fonts(&egui_ctx, None, typo.ui_casual, typo.telemetry_mono);
    let egui_winit = EguiWinitState::new(
        egui_ctx.clone(),
        egui::ViewportId::ROOT,
        window,
        None,
        None,
        None,
    );
    let mut egui_wgpu = Renderer::new(&acquired.device, config.format, RendererOptions::default());
    egui_wgpu
        .callback_resources
        .insert(SdfRenderResources::new(&acquired.device, config.format));
    Ok(EguiWgpuBundle {
        surface,
        config,
        device: Arc::new(acquired.device),
        queue: Arc::new(acquired.queue),
        egui_ctx,
        egui_winit,
        egui_wgpu,
    })
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::M3eDimensions;

    #[test]
    fn loads_typography_for_egui_bundle() -> Result<(), vstrem_tokens::TokenError> {
        let dims = M3eDimensions::embedded()?;
        assert!(dims.typography.ui_casual.casl.is_finite());
        Ok(())
    }
}
