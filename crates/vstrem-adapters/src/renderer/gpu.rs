//! Headless and surface-capable `wgpu` VRM renderer with premultiplied transparent RGBA output.

use std::sync::Arc;

use vstrem_domain::AppState;

use super::gpu_init::request_best_adapter;
use super::gpu_mesh::{
    GpuMesh, MeshUploadCtx, OwnedUniformBuffers, create_uniform_buffers, upload_gpu_mesh,
};
use super::gpu_pass::{OffscreenSubmitCtx, submit_offscreen_frame};
use super::gpu_pipelines::{VrmPipelineSet, create_particle_pipeline, create_vrm_pipeline_set};
use super::gpu_readback::{OffscreenTargets, create_offscreen_targets, readback_offscreen_rgba};
use super::gpu_types::{
    RenderConfig, RenderPassOptions, RenderedFrame, create_linear_sampler,
    create_particle_bind_group,
};
use super::gpu_upload::{MeshPaletteFrame, build_particle_scene, upload_mesh_palettes};
use super::pose::{compute_camera_matrices, compute_posed_world_transforms};
use super::spring::{SpringBoneSolver, spring_solver_from_asset};
use super::uniforms::CameraUniformInput;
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
    staged_spring_solver: SpringBoneSolver,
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
            staged_spring_solver: SpringBoneSolver::default(),
        }
    }

    /// Uploads a [`LoadedVrmAsset`] to the GPU and resets both `SpringBone` solvers.
    pub fn load_avatar(&mut self, asset: LoadedVrmAsset) {
        self.spring_solver = spring_solver_from_asset(&asset);
        self.staged_spring_solver = self.spring_solver.clone();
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

    /// Renders one frame of the active VRM avatar + `StageFx` particles to the transparent
    /// offscreen `Rgba8UnormSrgb` texture owned by this renderer.
    pub fn render_offscreen(&mut self, state: &AppState, dt_s: f32) {
        let aspect = f32::from(u16::try_from(self.targets.width).unwrap_or(1280))
            / f32::from(u16::try_from(self.targets.height).unwrap_or(720)).max(1.0);
        let ctx = FrameUploadCtx {
            dt_s,
            aspect,
            opts: RenderPassOptions::default(),
        };
        upload_frame_uniforms(self, state, ctx);
        encode_and_submit(self, &self.targets, state);
    }

    /// Renders one frame into an external [`OffscreenTargets`] with default (`FullRender`) options.
    pub fn render_to_target(&mut self, targets: &OffscreenTargets, state: &AppState, dt_s: f32) {
        self.render_to_target_with_options(targets, state, dt_s, RenderPassOptions::default());
    }

    /// Renders one frame into an external [`OffscreenTargets`] with explicit [`RenderPassOptions`].
    pub fn render_to_target_with_options(
        &mut self,
        targets: &OffscreenTargets,
        state: &AppState,
        dt_s: f32,
        opts: RenderPassOptions,
    ) {
        let aspect = state.camera.aspect_ratio.ratio();
        upload_frame_uniforms(self, state, FrameUploadCtx { dt_s, aspect, opts });
        encode_and_submit(self, targets, state);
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
}

fn encode_and_submit(renderer: &VrmRenderer, targets: &OffscreenTargets, state: &AppState) {
    let ctx = OffscreenSubmitCtx {
        pipelines: &renderer.vrm_pipelines,
        meshes: &renderer.gpu_meshes,
        particle_pipeline: &renderer.particle_pipeline,
        particle_bg: &renderer.particle_bg,
        state,
    };
    submit_offscreen_frame(&renderer.device, &renderer.queue, targets, &ctx);
}

#[derive(Clone, Copy)]
struct FrameUploadCtx {
    dt_s: f32,
    aspect: f32,
    opts: RenderPassOptions,
}

fn upload_frame_uniforms(renderer: &mut VrmRenderer, state: &AppState, ctx: FrameUploadCtx) {
    let mut cam_state = state.camera;
    if ctx.opts.turntable_yaw_rad.is_finite() {
        cam_state.yaw_rad += ctx.opts.turntable_yaw_rad;
    }
    let (view_proj, eye) = compute_camera_matrices(&cam_state, ctx.aspect);
    let cam = CameraUniformInput {
        view_proj,
        eye,
        target: cam_state.target,
    };
    let particle_scene = build_particle_scene(cam, state);
    renderer.queue.write_buffer(
        &renderer.uniforms.scene,
        0,
        bytemuck::bytes_of(&particle_scene),
    );
    if let Some(asset) = &renderer.asset {
        let base_world = compute_posed_world_transforms(asset, state, &[]);
        let solver = if ctx.opts.use_staged_springs {
            &mut renderer.staged_spring_solver
        } else {
            &mut renderer.spring_solver
        };
        let springs =
            solver.step_with_groups(&base_world, &state.wind, &state.spring_groups, ctx.dt_s);
        let final_world = compute_posed_world_transforms(asset, state, &springs);
        let frame = MeshPaletteFrame {
            asset,
            world_transforms: &final_world,
            camera: cam,
            state,
            debug_view: ctx.opts.debug_view,
        };
        upload_mesh_palettes(&renderer.queue, &renderer.gpu_meshes, &frame);
    }
}

#[cfg(test)]
mod tests {
    use crate::renderer::gpu_types::RenderConfig;

    #[test]
    fn default_render_config_is_720p() {
        assert_eq!(
            RenderConfig::default(),
            RenderConfig {
                width: 1280,
                height: 720
            }
        );
    }
}
