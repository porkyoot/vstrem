//! Headless and surface-capable `wgpu` VRM renderer with premultiplied transparent RGBA output.

use std::sync::Arc;

use vstrem_domain::AppState;

use super::gizmo_pipeline::OverlayPipelineSet;
use super::gizmo_scene::{GizmoSceneCtx, build_gizmo_vertices, build_prop_vertices};
use super::gpu_init::request_best_adapter;
use super::gpu_mesh::{
    GpuMesh, MeshUploadCtx, OwnedUniformBuffers, create_uniform_buffers, upload_gpu_mesh,
};
use super::gpu_pass::{OffscreenSubmitCtx, submit_offscreen_frame};
use super::gpu_pipelines::{VrmPipelineSet, create_vrm_pipeline_set};
use super::gpu_readback::{OffscreenTargets, create_offscreen_targets, readback_offscreen_rgba};
use super::gpu_types::{RenderConfig, RenderPassOptions, RenderedFrame, create_linear_sampler};
use super::gpu_upload::{FrameUploadCtx, SceneUploadTarget, upload_scene_and_pose};
use super::spring::{SpringBoneSolver, spring_solver_from_asset};
use crate::error::AdapterError;
use crate::vrm::LoadedVrmAsset;

/// Headless & window-capable `wgpu` VRM renderer.
pub struct VrmRenderer {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    targets: OffscreenTargets,
    vrm_bgl: wgpu::BindGroupLayout,
    vrm_pipelines: VrmPipelineSet,
    overlays: OverlayPipelineSet,
    uniforms: OwnedUniformBuffers,
    mesh_sampler: wgpu::Sampler,
    asset: Option<LoadedVrmAsset>,
    gpu_meshes: Vec<GpuMesh>,
    spring_solver: SpringBoneSolver,
    staged_spring_solver: SpringBoneSolver,
    last_staged_world: Vec<glam::Mat4>,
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
        let uniforms = create_uniform_buffers(&device);
        let overlays = OverlayPipelineSet::new(&device, &uniforms.scene);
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
            overlays,
            uniforms,
            mesh_sampler,
            asset: None,
            gpu_meshes: Vec::new(),
            spring_solver: SpringBoneSolver::default(),
            staged_spring_solver: SpringBoneSolver::default(),
            last_staged_world: Vec::new(),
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
    /// Returns the loaded VRM asset and last posed `StagedTarget` node world transforms.
    #[must_use]
    pub fn staged_pose_snapshot(&self) -> (Option<&LoadedVrmAsset>, &[glam::Mat4]) {
        (self.asset.as_ref(), &self.last_staged_world)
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
        let world = upload_frame_uniforms(self, state, ctx);
        let input = EncodeInput {
            state,
            world: &world,
            gizmo_route: None,
        };
        encode_and_submit(self, &self.targets, input);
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
        let world = upload_frame_uniforms(self, state, FrameUploadCtx { dt_s, aspect, opts });
        if opts.use_staged_springs {
            self.last_staged_world.clone_from(&world);
        }
        let input = EncodeInput {
            state,
            world: &world,
            gizmo_route: opts.gizmo_route,
        };
        encode_and_submit(self, targets, input);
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

#[derive(Clone, Copy)]
struct EncodeInput<'a> {
    state: &'a AppState,
    world: &'a [glam::Mat4],
    gizmo_route: Option<vstrem_domain::StudioRoute>,
}

fn encode_and_submit(renderer: &VrmRenderer, targets: &OffscreenTargets, input: EncodeInput<'_>) {
    let gctx = GizmoSceneCtx {
        state: input.state,
        asset: renderer.asset.as_ref(),
        world: input.world,
        pal: &renderer.overlays.palette,
    };
    let prop_verts = build_prop_vertices(&gctx);
    let gizmo_verts = input
        .gizmo_route
        .map_or_else(Vec::new, |r| build_gizmo_vertices(r, &gctx));
    let ctx = OffscreenSubmitCtx {
        pipelines: &renderer.vrm_pipelines,
        meshes: &renderer.gpu_meshes,
        particle_pipeline: &renderer.overlays.particle,
        particle_bg: &renderer.overlays.particle_bg,
        prop_pipeline: &renderer.overlays.prop,
        gizmo_pipeline: &renderer.overlays.gizmo,
        gizmo_bg: &renderer.overlays.gizmo_bg,
        prop_verts: &prop_verts,
        gizmo_verts: &gizmo_verts,
        state: input.state,
    };
    submit_offscreen_frame(&renderer.device, &renderer.queue, targets, &ctx);
}

fn upload_frame_uniforms(
    renderer: &mut VrmRenderer,
    state: &AppState,
    ctx: FrameUploadCtx,
) -> Vec<glam::Mat4> {
    let solver = if ctx.opts.use_staged_springs {
        &mut renderer.staged_spring_solver
    } else {
        &mut renderer.spring_solver
    };
    let mut target = SceneUploadTarget {
        queue: &renderer.queue,
        scene_buf: &renderer.uniforms.scene,
        asset: renderer.asset.as_ref(),
        gpu_meshes: &renderer.gpu_meshes,
        solver,
    };
    upload_scene_and_pose(&mut target, state, ctx)
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_render_config_is_720p() {
        let cfg = crate::renderer::gpu_types::RenderConfig::default();
        assert_eq!((cfg.width, cfg.height), (1280, 720));
    }
}
