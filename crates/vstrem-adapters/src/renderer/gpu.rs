//! Headless and surface-capable `wgpu` VRM renderer with premultiplied transparent RGBA output.

use std::sync::Arc;

use vstrem_domain::AppState;
use wgpu::util::DeviceExt;

use super::gpu_mesh::{
    GpuMesh, OwnedUniformBuffers, ParticlePassInput, VrmPassInput, create_uniform_buffers,
    encode_offscreen_pass, upload_gpu_mesh,
};
use super::gpu_pipelines::{create_blit_pipeline, create_particle_pipeline, create_vrm_pipeline};
use super::gpu_readback::{
    OffscreenTargets, create_offscreen_targets, readback_offscreen_rgba, request_best_adapter,
};
use super::gpu_types::{RenderConfig, RenderedFrame, create_blit_bind_group};
use super::morph::resolve_morph_weights;
use super::pose::{compute_camera_matrices, compute_posed_world_transforms, compute_skin_palette};
use super::spring::SpringBoneSolver;
use super::uniforms::{
    BonePaletteUniform, CameraUniformInput, MaterialUniformInput, MorphWeightsUniform,
    build_particle_instances, build_scene_uniforms,
};
use crate::error::AdapterError;
use crate::vrm::LoadedVrmAsset;

/// Headless & window-capable `wgpu` VRM renderer.
pub struct VrmRenderer {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    targets: OffscreenTargets,
    vrm_bgl: wgpu::BindGroupLayout,
    vrm_pipeline: wgpu::RenderPipeline,
    particle_pipeline: wgpu::RenderPipeline,
    particle_bg: wgpu::BindGroup,
    uniforms: OwnedUniformBuffers,
    sampler: wgpu::Sampler,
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
        let (vrm_bgl, vrm_pipeline) = create_vrm_pipeline(&device);
        let (particle_bgl, particle_pipeline) = create_particle_pipeline(&device);
        let uniforms = create_uniform_buffers(&device);
        let particle_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("particle_bg"),
            layout: &particle_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.scene.as_entire_binding(),
            }],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("vstrem_blit_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        Self {
            device,
            queue,
            targets,
            vrm_bgl,
            vrm_pipeline,
            particle_pipeline,
            particle_bg,
            uniforms,
            sampler,
            asset: None,
            gpu_meshes: Vec::new(),
            spring_solver: SpringBoneSolver::default(),
        }
    }

    /// Uploads a [`LoadedVrmAsset`] to the GPU and resets the `SpringBone` solver.
    pub fn load_avatar(&mut self, asset: LoadedVrmAsset) {
        self.spring_solver = SpringBoneSolver::from_asset(&asset);
        self.gpu_meshes = asset
            .meshes
            .iter()
            .map(|mesh| upload_gpu_mesh(&self.device, &self.vrm_bgl, &self.uniforms, mesh))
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

    /// Creates a blit pipeline + bind group targeting `surface_format` for `--preview-window`.
    #[must_use]
    pub fn create_preview_blit(
        &self,
        surface_format: wgpu::TextureFormat,
    ) -> (wgpu::RenderPipeline, wgpu::BindGroup) {
        let (layout, pipeline) = create_blit_pipeline(&self.device, surface_format);
        let bg = create_blit_bind_group(
            &self.device,
            &layout,
            &self.targets.color_view,
            &self.sampler,
        );
        (pipeline, bg)
    }

    /// Renders one frame of the active VRM avatar + `StageFx` particles to the transparent
    /// offscreen `Rgba8UnormSrgb` texture.
    pub fn render_offscreen(&mut self, state: &AppState, dt_s: f32) {
        self.upload_frame_uniforms(state, dt_s);
        let particles = build_particle_instances(state);
        let particle_buf = (!particles.is_empty()).then(|| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("stage_fx_particles"),
                    contents: bytemuck::cast_slice(&particles),
                    usage: wgpu::BufferUsages::VERTEX,
                })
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
                pipeline: &self.vrm_pipeline,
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
        let mat = self.gpu_meshes.first().map_or(
            MaterialUniformInput {
                base_color: [1.0; 4],
                shade_color: [0.6, 0.6, 0.7, 1.0],
            },
            |m| MaterialUniformInput {
                base_color: m.base_color,
                shade_color: m.shade_color,
            },
        );
        let mut scene_u =
            build_scene_uniforms(CameraUniformInput { view_proj, eye }, &state.lighting, mat);
        if let Some(m) = self.gpu_meshes.first() {
            scene_u.morph_meta = [m.vertex_count, m.target_count, 0, 0];
        }
        self.queue
            .write_buffer(&self.uniforms.scene, 0, bytemuck::bytes_of(&scene_u));

        if let Some(asset) = &self.asset {
            let base_world = compute_posed_world_transforms(asset, state, &[]);
            let springs = self.spring_solver.step(&base_world, &state.wind, dt_s);
            let final_world = compute_posed_world_transforms(asset, state, &springs);
            let palette = compute_skin_palette(asset, &final_world);
            self.queue.write_buffer(
                &self.uniforms.bones,
                0,
                bytemuck::bytes_of(&BonePaletteUniform::from_mats(&palette)),
            );
            let weights = resolve_morph_weights(&state.expression, &asset.expression_bindings);
            self.queue.write_buffer(
                &self.uniforms.morphs,
                0,
                bytemuck::bytes_of(&MorphWeightsUniform::from_weights(&weights)),
            );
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
