//! Headless and surface-capable `wgpu` VRM renderer with premultiplied transparent RGBA output.

use std::sync::Arc;

use vstrem_domain::AppState;

use super::gpu_init::request_best_adapter;
use super::gpu_mesh::{
    GpuMesh, MeshUploadCtx, OwnedUniformBuffers, create_uniform_buffers, upload_gpu_mesh,
};
use super::gpu_pass::{
    MeshPaletteFrame, ParticlePassInput, VrmPassInput, build_particle_scene, encode_offscreen_pass,
    upload_mesh_palettes,
};
use super::gpu_pipelines::{
    VrmPipelineSet, create_blit_pipeline, create_particle_pipeline, create_vrm_pipeline_set,
};
use super::gpu_readback::{OffscreenTargets, create_offscreen_targets, readback_offscreen_rgba};
use super::gpu_types::{
    RenderConfig, RenderedFrame, create_blit_bind_group, create_init_buf, create_linear_sampler,
    create_particle_bind_group,
};
use super::pipeline_set::PreviewBlitResources;
use super::pose::{compute_camera_matrices, compute_posed_world_transforms};
use super::spring::{SpringBoneSolver, spring_solver_from_asset};
use super::uniforms::{CameraUniformInput, build_particle_instances};
use crate::error::AdapterError;
use crate::vrm::LoadedVrmAsset;

/// Headless & window-capable `wgpu` VRM renderer.
pub struct VrmRenderer {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    targets: OffscreenTargets,
    vrm_bgl: wgpu::BindGroupLayout,
    vrm_pipelines: VrmPipelineSet,
    particle_pipeline: wgpu::RenderPipeline,
    particle_bg: wgpu::BindGroup,
    uniforms: OwnedUniformBuffers,
    mesh_sampler: wgpu::Sampler,
    asset: Option<LoadedVrmAsset>,
    gpu_meshes: Vec<GpuMesh>,
    spring_solver: SpringBoneSolver,
}

impl VrmRenderer {
    /// Initializes a headless `wgpu` device and VRM render pipelines (falling back to software
    /// adapter if no hardware GPU is available, e.g., in CI).
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::GpuInit`] if no `wgpu` adapter or device can be created.
    pub async fn new_headless(config: RenderConfig) -> Result<Self, AdapterError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = request_best_adapter(&instance, None).await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| AdapterError::GpuInit(format!("request_device: {e}")))?;
        Ok(Self::from_device(Arc::new(device), Arc::new(queue), config))
    }

    /// Creates a [`VrmRenderer`] from an existing `wgpu` device and queue (e.g. shared with `winit`).
    #[must_use]
    pub fn from_device(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        config: RenderConfig,
    ) -> Self {
        let targets = create_offscreen_targets(&device, config.width, config.height);
        let (vrm_bgl, vrm_pipelines) = create_vrm_pipeline_set(&device);
        let (particle_bgl, particle_pipeline) = create_particle_pipeline(&device);
        let uniforms = create_uniform_buffers(&device);
        let particle_bg = create_particle_bind_group(&device, &particle_bgl, &uniforms.scene);
        let mesh_sampler = create_linear_sampler(
            &device,
            "vstrem_vrm_mesh_sampler",
            wgpu::AddressMode::Repeat,
        );
        Self {
            device,
            queue,
            targets,
            vrm_bgl,
            vrm_pipelines,
            particle_pipeline,
            particle_bg,
            uniforms,
            mesh_sampler,
            asset: None,
            gpu_meshes: Vec::new(),
            spring_solver: SpringBoneSolver::default(),
        }
    }

    /// Uploads a [`LoadedVrmAsset`] to the GPU and resets the `SpringBone` solver.
    pub fn load_avatar(&mut self, asset: LoadedVrmAsset) {
        self.spring_solver = spring_solver_from_asset(&asset);
        let ctx = MeshUploadCtx {
            device: &self.device,
            queue: &self.queue,
            bgl: &self.vrm_bgl,
            sampler: &self.mesh_sampler,
        };
        self.gpu_meshes = asset
            .meshes
            .iter()
            .map(|mesh| upload_gpu_mesh(&ctx, mesh))
            .collect();
        self.asset = Some(asset);
    }

    /// Returns a shared reference to the underlying `wgpu::Device`.
    #[must_use]
    pub const fn device(&self) -> &Arc<wgpu::Device> {
        &self.device
    }

    /// Returns a shared reference to the underlying `wgpu::Queue`.
    #[must_use]
    pub const fn queue(&self) -> &Arc<wgpu::Queue> {
        &self.queue
    }

    /// Returns the offscreen target dimensions `(width, height)` in pixels.
    #[must_use]
    pub const fn offscreen_size(&self) -> (u32, u32) {
        (self.targets.width, self.targets.height)
    }

    /// Creates blit pipeline & bind group resources targeting `surface_format` for `--preview-window`.
    #[must_use]
    pub fn create_preview_blit(&self, surface_format: wgpu::TextureFormat) -> PreviewBlitResources {
        let (layout, pipeline) = create_blit_pipeline(&self.device, surface_format);
        let sampler = create_linear_sampler(
            &self.device,
            "vstrem_preview_blit_sampler",
            wgpu::AddressMode::ClampToEdge,
        );
        let bind_group =
            create_blit_bind_group(&self.device, &layout, &self.targets.color_view, &sampler);
        PreviewBlitResources {
            layout,
            pipeline,
            bind_group,
            sampler,
        }
    }

    /// Renders one frame of the active VRM avatar + `StageFx` particles to the transparent
    /// offscreen `Rgba8UnormSrgb` texture.
    pub fn render_offscreen(&mut self, state: &AppState, dt_s: f32) {
        self.upload_frame_uniforms(state, dt_s);
        let particles = build_particle_instances(state);
        let particle_buf = (!particles.is_empty()).then(|| {
            create_init_buf(
                &self.device,
                "stage_fx_particles",
                bytemuck::cast_slice(&particles),
                wgpu::BufferUsages::VERTEX,
            )
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("vstrem_offscreen_enc"),
            });
        encode_offscreen_pass(
            &mut encoder,
            &self.targets,
            &VrmPassInput {
                pipelines: &self.vrm_pipelines,
                meshes: &self.gpu_meshes,
            },
            &ParticlePassInput {
                pipeline: &self.particle_pipeline,
                bind_group: &self.particle_bg,
                buffer: particle_buf.as_ref(),
                count: u32::try_from(particles.len()).unwrap_or(0),
            },
        );
        self.queue.submit(std::iter::once(encoder.finish()));
    }

    /// Renders one frame and reads back tightly packed premultiplied RGBA8 bytes
    /// (used for `PipeWire` memory-buffer fallback and headless CI verification).
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::GpuRender`] if GPU buffer mapping fails.
    pub fn render_and_readback(
        &mut self,
        state: &AppState,
        dt_s: f32,
    ) -> Result<RenderedFrame, AdapterError> {
        self.render_offscreen(state, dt_s);
        readback_offscreen_rgba(&self.device, &self.queue, &self.targets)
    }

    fn upload_frame_uniforms(&mut self, state: &AppState, dt_s: f32) {
        let aspect = f32::from(u16::try_from(self.targets.width).unwrap_or(1280))
            / f32::from(u16::try_from(self.targets.height).unwrap_or(720)).max(1.0);
        let (view_proj, eye) = compute_camera_matrices(&state.camera, aspect);
        let cam = CameraUniformInput {
            view_proj,
            eye,
            target: state.camera.target,
        };
        let particle_scene = build_particle_scene(cam, state);
        self.queue
            .write_buffer(&self.uniforms.scene, 0, bytemuck::bytes_of(&particle_scene));

        if let Some(asset) = &self.asset {
            let base_world = compute_posed_world_transforms(asset, state, &[]);
            let springs = self.spring_solver.step(&base_world, &state.wind, dt_s);
            let final_world = compute_posed_world_transforms(asset, state, &springs);
            let frame = MeshPaletteFrame {
                asset,
                world_transforms: &final_world,
                camera: cam,
                state,
            };
            upload_mesh_palettes(&self.queue, &self.gpu_meshes, &frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::renderer::gpu_types::RenderConfig;

    #[test]
    fn default_render_config_is_720p() {
        let cfg = RenderConfig::default();
        assert_eq!(cfg.width, 1280);
        assert_eq!(cfg.height, 720);
    }
}
