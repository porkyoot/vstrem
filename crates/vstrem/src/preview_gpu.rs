//! `wgpu` surface initialization and blit presentation helpers for `--preview-window`.

use std::sync::Arc;

use vstrem_adapters::{
    LoadedVrmAsset, PipeWireConfig, PipeWireVideoSink, RenderConfig, VrmRenderer,
    acquire_gpu_device_blocking, build_surface_config,
};
use vstrem_domain::AppState;
use winit::window::Window;

use crate::preview_cam::FaceCamOverlay;
use crate::preview_viewport::{
    ViewportRect, compute_aspect_viewport, compute_pip_viewport, solarized_stage_clear_color,
};

/// Configuration for the minimal `--preview-window`.
#[derive(Debug, Clone)]
pub struct PreviewConfig {
    /// Window and offscreen render width in pixels.
    pub width: u32,
    /// Window and offscreen render height in pixels.
    pub height: u32,
    /// Optional `V4L2` device path (e.g. `"/dev/video10"`) for face-tracking camera preview.
    pub camera_device: Option<String>,
}

/// Live GPU surface, VRM offscreen renderer, blit pipeline, face-cam `PiP`, and `PipeWire` sink.
pub struct PreviewGpuState {
    pub window: Arc<Window>,
    pub surface: wgpu::Surface<'static>,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub renderer: VrmRenderer,
    pub blit_pipeline: wgpu::RenderPipeline,
    pub blit_bg: wgpu::BindGroup,
    pub face_cam: FaceCamOverlay,
    pub pipewire_sink: PipeWireVideoSink,
}

pub fn init_preview_gpu(
    window: Arc<Window>,
    config: &PreviewConfig,
) -> Result<PreviewGpuState, String> {
    let instance_desc =
        wgpu::InstanceDescriptor::new_with_display_handle(Box::new(Arc::clone(&window)));
    let instance = wgpu::Instance::new(instance_desc);
    let surface = instance
        .create_surface(Arc::clone(&window))
        .map_err(|e| format!("create_surface: {e}"))?;
    let acquired =
        acquire_gpu_device_blocking(&instance, Some(&surface)).map_err(|e| e.to_string())?;
    let surface_config =
        build_surface_config(&surface, &acquired.adapter, config.width, config.height);
    surface.configure(&acquired.device, &surface_config);

    let renderer = VrmRenderer::from_device(
        Arc::new(acquired.device),
        Arc::new(acquired.queue),
        RenderConfig {
            width: config.width,
            height: config.height,
        },
    );
    let blit = renderer.create_preview_blit(surface_config.format);
    let face_cam = FaceCamOverlay::new(renderer.device(), &blit, config.camera_device.as_deref());
    window.set_title(&face_cam.window_title());
    let pipewire_sink = PipeWireVideoSink::open(PipeWireConfig {
        width: config.width,
        height: config.height,
        ..PipeWireConfig::default()
    });
    Ok(PreviewGpuState {
        window,
        surface,
        surface_config,
        renderer,
        blit_pipeline: blit.pipeline,
        blit_bg: blit.bind_group,
        face_cam,
        pipewire_sink,
    })
}

pub fn render_and_present(
    gpu: &mut PreviewGpuState,
    state: &AppState,
    new_vrm: Option<LoadedVrmAsset>,
    dt_s: f32,
) {
    if let Some(asset) = new_vrm {
        gpu.renderer.load_avatar(asset);
    }
    gpu.face_cam.upload_latest(gpu.renderer.queue());
    if gpu.pipewire_sink.is_active() {
        match gpu.renderer.render_and_readback(state, dt_s) {
            Ok(frame) => {
                if let Err(err) =
                    gpu.pipewire_sink
                        .submit_rgba_frame(frame.width, frame.height, &frame.rgba)
                {
                    tracing::warn!(error = %err, "preview_pipewire_submit_failed");
                }
            }
            Err(err) => tracing::warn!(error = %err, "preview_readback_failed"),
        }
    } else {
        gpu.renderer.render_offscreen(state, dt_s);
    }
    blit_to_surface(gpu);
}

fn blit_to_surface(gpu: &PreviewGpuState) {
    let (wgpu::CurrentSurfaceTexture::Success(surface_tex)
    | wgpu::CurrentSurfaceTexture::Suboptimal(surface_tex)) = gpu.surface.get_current_texture()
    else {
        return;
    };
    let view = surface_tex
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder =
        gpu.renderer
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("preview_blit_enc"),
            });
    encode_blit_pass(&mut encoder, &view, gpu);
    gpu.renderer
        .queue()
        .submit(std::iter::once(encoder.finish()));
    gpu.renderer.queue().present(surface_tex);
}

fn encode_blit_pass(
    encoder: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    gpu: &PreviewGpuState,
) {
    let (src_w, src_h) = gpu.renderer.offscreen_size();
    let vp: ViewportRect = compute_aspect_viewport(
        gpu.surface_config.width,
        gpu.surface_config.height,
        src_w,
        src_h,
    );
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("preview_blit_pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(solarized_stage_clear_color()),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_viewport(vp.x, vp.y, vp.width, vp.height, 0.0, 1.0);
    pass.set_pipeline(&gpu.blit_pipeline);
    pass.set_bind_group(0, &gpu.blit_bg, &[]);
    pass.draw(0..3, 0..1);
    if gpu.face_cam.should_draw() {
        let pip = compute_pip_viewport(gpu.surface_config.width, gpu.surface_config.height);
        pass.set_viewport(pip.x, pip.y, pip.width, pip.height, 0.0, 1.0);
        pass.set_bind_group(0, gpu.face_cam.bind_group(), &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::PreviewConfig;
    use crate::preview_viewport::{compute_aspect_viewport, compute_pip_viewport};

    #[test]
    fn preview_config_viewports_preserve_aspect_and_place_pip_inside_surface() {
        let cfg = PreviewConfig {
            width: 1280,
            height: 720,
            camera_device: None,
        };
        let main = compute_aspect_viewport(1920, 1080, cfg.width, cfg.height);
        assert!((main.width - 1920.0).abs() < 1.0);
        assert!((main.height - 1080.0).abs() < 1.0);

        let portrait = compute_aspect_viewport(800, 1200, cfg.width, cfg.height);
        assert!(portrait.width <= 800.0);
        assert!(portrait.height < 1200.0);
        assert!(portrait.y > 0.0);

        let pip = compute_pip_viewport(cfg.width, cfg.height);
        assert!(pip.x > 0.0 && pip.y > 0.0);
        assert!(pip.x + pip.width <= 1280.0);
        assert!(pip.y + pip.height <= 720.0);
    }
}
