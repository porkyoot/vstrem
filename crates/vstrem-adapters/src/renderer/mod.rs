//! `wgpu` VRM 3D renderer, pure pose/SpringBone/morph solvers, and GPU uniform packing.

mod apose;
mod camera_mat;
mod expr_names;
mod gizmo_anchors;
mod gizmo_overlays;
mod gizmo_pipeline;
pub mod gizmo_primitives;
pub mod gizmo_scene;
pub mod gpu;
mod gpu_init;
mod gpu_mesh;
mod gpu_pass;
mod gpu_pipelines;
mod gpu_readback;
mod gpu_types;
mod gpu_upload;
mod material_expr;
pub mod morph;
mod mtoon_override;
mod pipeline_set;
pub mod pose;
pub mod shaders;
pub mod spring;
pub mod uniforms;
mod uniforms_gpu;

pub use self::gizmo_scene::{
    BONE_GIZMO_RADIUS_M, PROP_GIZMO_AXIS_LEN_M, active_prop_world_center, avatar_gizmo_scale,
    resolve_bone_world, resolve_prop_anchor_world,
};
pub use self::gpu::VrmRenderer;
pub use self::gpu_init::{
    AcquiredGpuDevice, acquire_gpu_device_blocking, block_on_wgpu, build_surface_config,
    request_adapter_and_device, request_best_adapter,
};
pub use self::gpu_readback::{
    OffscreenTargets, aligned_rgba_bytes_per_row, create_offscreen_targets, readback_offscreen_rgba,
};
pub use self::gpu_types::{RenderConfig, RenderPassOptions, RenderedFrame};
pub use self::morph::{MAX_MORPH_TARGETS, expression_weight_for_name, resolve_morph_weights};
pub use self::pipeline_set::PreviewBlitResources;
pub use self::pose::{
    MAX_SKIN_BONES, compute_camera_matrices, compute_posed_world_transforms, compute_skin_palette,
};
pub use self::spring::SpringBoneSolver;
