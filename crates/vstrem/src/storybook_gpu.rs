//! `wgpu` surface & `egui-wgpu` rendering helpers for the interactive Storybook window.

use std::sync::Arc;

use egui::Context;
use egui_wgpu::wgpu::{
    self, Adapter, Color, CommandEncoderDescriptor, CompositeAlphaMode, Device, DeviceDescriptor,
    Instance, InstanceDescriptor, LoadOp, Operations, PresentMode, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, RequestAdapterOptions, StoreOp, Surface,
    SurfaceConfiguration, TextureFormat, TextureUsages, TextureViewDescriptor,
};
use egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor};
use egui_winit::State as EguiWinitState;
use vstrem_adapters::ui_painter::{SdfRenderResources, configure_recursive_fonts};
use vstrem_ui_theme::ResolvedTheme;
use winit::window::Window;

use crate::storybook_session::StorybookSession;
use crate::storybook_ui::draw_storybook_ui;

pub struct StorybookGpu {
    pub window: Arc<Window>,
    pub surface: Surface<'static>,
    pub config: SurfaceConfiguration,
    pub device: Device,
    pub queue: Queue,
    pub egui_ctx: Context,
    pub egui_winit: EguiWinitState,
    pub egui_wgpu: Renderer,
}

struct AcquiredGpu {
    adapter: Adapter,
    device: Device,
    queue: Queue,
}

fn acquire_device(instance: &Instance, surface: &Surface<'static>) -> Result<AcquiredGpu, String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("tokio init: {e}"))?;
    rt.block_on(async {
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(surface),
                ..RequestAdapterOptions::default()
            })
            .await
            .map_err(|e| format!("storybook adapter: {e}"))?;
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor::default())
            .await
            .map_err(|e| format!("storybook device: {e}"))?;
        Ok(AcquiredGpu {
            adapter,
            device,
            queue,
        })
    })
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

pub fn init_storybook_gpu(
    window: Arc<Window>,
    session: &StorybookSession,
) -> Result<StorybookGpu, String> {
    let instance = Instance::new(InstanceDescriptor::new_with_display_handle(Box::new(
        Arc::clone(&window),
    )));
    let surface = instance
        .create_surface(Arc::clone(&window))
        .map_err(|e| format!("storybook surface: {e}"))?;
    let acquired = acquire_device(&instance, &surface)?;
    let size = window.inner_size();
    let config = build_surface_cfg(&surface, &acquired.adapter, size.width, size.height);
    surface.configure(&acquired.device, &config);
    let egui_ctx = Context::default();
    configure_recursive_fonts(
        &egui_ctx,
        None,
        session.dims.typography.ui_casual,
        session.dims.typography.telemetry_mono,
    );
    let egui_winit = EguiWinitState::new(
        egui_ctx.clone(),
        egui::ViewportId::ROOT,
        &window,
        None,
        None,
        None,
    );
    let mut egui_wgpu = Renderer::new(&acquired.device, config.format, RendererOptions::default());
    egui_wgpu
        .callback_resources
        .insert(SdfRenderResources::new(&acquired.device, config.format));
    Ok(StorybookGpu {
        window,
        surface,
        config,
        device: acquired.device,
        queue: acquired.queue,
        egui_ctx,
        egui_winit,
        egui_wgpu,
    })
}

pub fn render_storybook_frame(gpu: &mut StorybookGpu, session: &mut StorybookSession) {
    let raw_input = gpu.egui_winit.take_egui_input(&gpu.window);
    let mut output = gpu
        .egui_ctx
        .run_ui(raw_input, |ui| draw_storybook_ui(ui, session));
    gpu.egui_winit
        .handle_platform_output(&gpu.window, output.platform_output);
    let ppp = gpu.egui_ctx.pixels_per_point();
    let tris = gpu.egui_ctx.tessellate(output.shapes, ppp);
    for (id, deltas) in &output.textures_delta.set {
        for delta in deltas {
            gpu.egui_wgpu
                .update_texture(&gpu.device, &gpu.queue, *id, delta);
        }
    }
    submit_surface_frame(gpu, session, &tris, ppp);
    for id in &output.textures_delta.free {
        gpu.egui_wgpu.free_texture(id);
    }
    output.textures_delta.clear();
}

fn clear_color_for(theme: &ResolvedTheme) -> Color {
    let bg = theme.surfaces.level0_canvas.to_linear_rgba(1.0);
    Color {
        r: f64::from(bg[0]),
        g: f64::from(bg[1]),
        b: f64::from(bg[2]),
        a: 1.0,
    }
}

fn record_egui_pass(
    gpu: &mut StorybookGpu,
    view: &wgpu::TextureView,
    theme: &ResolvedTheme,
    tris: &[egui::ClippedPrimitive],
) -> wgpu::CommandBuffer {
    let screen = ScreenDescriptor {
        size_in_pixels: [gpu.config.width, gpu.config.height],
        pixels_per_point: gpu.egui_ctx.pixels_per_point(),
    };
    let mut enc = gpu
        .device
        .create_command_encoder(&CommandEncoderDescriptor {
            label: Some("storybook_enc"),
        });
    let extra = gpu
        .egui_wgpu
        .update_buffers(&gpu.device, &gpu.queue, &mut enc, tris, &screen);
    let pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("storybook_pass"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(clear_color_for(theme)),
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    gpu.egui_wgpu
        .render(&mut pass.forget_lifetime(), tris, &screen);
    gpu.queue.submit(extra);
    enc.finish()
}

fn submit_surface_frame(
    gpu: &mut StorybookGpu,
    session: &StorybookSession,
    tris: &[egui::ClippedPrimitive],
    _ppp: f32,
) {
    let (wgpu::CurrentSurfaceTexture::Success(tex) | wgpu::CurrentSurfaceTexture::Suboptimal(tex)) =
        gpu.surface.get_current_texture()
    else {
        return;
    };
    let theme = ResolvedTheme::resolve(session.theme_mode, &session.palettes, &session.dims);
    let root = session
        .current_story()
        .build(&session.fixture, session.forced_state);
    if let Some(sdf) = gpu.egui_wgpu.callback_resources.get::<SdfRenderResources>() {
        sdf.sync_from_layout(&gpu.queue, &root, &theme);
    }
    let view = tex.texture.create_view(&TextureViewDescriptor::default());
    let cmd = record_egui_pass(gpu, &view, &theme, tris);
    gpu.queue.submit(std::iter::once(cmd));
    gpu.queue.present(tex);
}

#[cfg(test)]
mod tests {
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_theme::ResolvedTheme;

    use super::clear_color_for;

    #[test]
    fn computes_linear_clear_color_from_theme() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let dark = clear_color_for(&ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d));
        let light = clear_color_for(&ResolvedTheme::resolve(ThemeMode::SolarizedLight, &p, &d));
        assert!(light.r > dark.r);
        Ok(())
    }
}
