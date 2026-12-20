//! Per-mesh GPU uniform, morph-weight, and skinning-palette uploads for [`super::VrmRenderer`].

use vstrem_domain::{AppState, ShaderDebugView, ShaderPipelineMode};

use super::gpu_mesh::GpuMesh;
use super::material_expr::{ResolvedMaterialState, resolve_material_overrides};
use super::morph::{MorphTargetFilter, resolve_state_mesh_morph_weights};
use super::mtoon_override::apply_studio_mtoon_overrides;
use super::pose::compute_skin_palette;
use super::uniforms::{
    BonePaletteUniform, CameraUniformInput, MaterialUniformInput, MorphWeightsUniform,
    SceneUniforms, build_scene_uniforms,
};
use crate::vrm::{LoadedVrmAsset, MToonMaterialParams, MaterialAlphaMode, UvTransform};

/// Frame context for [`upload_mesh_palettes`].
struct MeshPaletteFrame<'a> {
    /// Loaded VRM asset owning all skin definitions.
    pub asset: &'a LoadedVrmAsset,
    /// Posed world-space node transforms.
    pub world_transforms: &'a [glam::Mat4],
    /// Camera view-projection and eye position.
    pub camera: CameraUniformInput,
    /// Current application state (CIELAB lighting).
    pub state: &'a AppState,
    /// Diagnostic shader isolation mode (`StagedTarget` only; `LiveTarget` always `FullRender`).
    pub debug_view: ShaderDebugView,
}

/// Builds the scene uniform block for the `StageFxSystem` particle billboard pass.
#[must_use]
fn build_particle_scene(camera: CameraUniformInput, state: &AppState) -> SceneUniforms {
    build_scene_uniforms(
        camera,
        &state.lighting,
        MaterialUniformInput {
            base_color: [1.0; 4],
            shade_color: [0.6, 0.6, 0.7, 1.0],
            mtoon: MToonMaterialParams::default(),
            uv_transform: UvTransform::default(),
            alpha_mode: MaterialAlphaMode::Blend,
            debug_view: ShaderDebugView::FullRender,
            unlit: false,
        },
    )
}

/// Uploads per-mesh scene uniforms (colors, UV transforms, `morph_meta`), morph weights,
/// and skinning palettes.
fn upload_mesh_palettes(queue: &wgpu::Queue, meshes: &[GpuMesh], frame: &MeshPaletteFrame<'_>) {
    for mesh in meshes {
        upload_single_mesh(queue, mesh, frame);
    }
}

fn upload_single_mesh(queue: &wgpu::Queue, mesh: &GpuMesh, frame: &MeshPaletteFrame<'_>) {
    let resolved_mat = resolve_material_overrides(
        &frame.state.expression,
        &frame.asset.expression_bindings,
        mesh.material_index,
        ResolvedMaterialState {
            base_color: mesh.base_color,
            shade_color: mesh.shade_color,
            uv_transform: mesh.base_uv_transform,
        },
    );
    let mat = MaterialUniformInput {
        base_color: resolved_mat.base_color,
        shade_color: resolved_mat.shade_color,
        mtoon: apply_studio_mtoon_overrides(mesh.mtoon, &frame.state.mtoon),
        uv_transform: resolved_mat.uv_transform,
        alpha_mode: mesh.alpha_mode,
        debug_view: frame.debug_view,
        unlit: frame.state.mtoon.pipeline == ShaderPipelineMode::Unlit,
    };
    let mut scene_u = build_scene_uniforms(frame.camera, &frame.state.lighting, mat);
    scene_u.morph_meta = [mesh.vertex_count, mesh.target_count, 0, 0];
    queue.write_buffer(&mesh.scene_buf, 0, bytemuck::bytes_of(&scene_u));

    let morph_w = resolve_state_mesh_morph_weights(
        frame.state,
        &frame.asset.expression_bindings,
        MorphTargetFilter {
            version: frame.asset.metadata.version,
            node_index: mesh.node_index,
            mesh_index: mesh.mesh_index,
        },
    );
    queue.write_buffer(
        &mesh.morph_buf,
        0,
        bytemuck::bytes_of(&MorphWeightsUniform::from_weights(&morph_w)),
    );
    upload_mesh_bones(queue, mesh, frame);
}

fn upload_mesh_bones(queue: &wgpu::Queue, mesh: &GpuMesh, frame: &MeshPaletteFrame<'_>) {
    let mut palette = compute_skin_palette(frame.asset, mesh.skin_index, frame.world_transforms);
    if mesh.skin_index.is_none()
        && let Some(node_idx) = mesh.node_index
        && let Some(&world) = frame.world_transforms.get(node_idx)
        && world.is_finite()
    {
        palette[0] = world;
    }
    queue.write_buffer(
        &mesh.bone_buf,
        0,
        bytemuck::bytes_of(&BonePaletteUniform::from_mats(&palette)),
    );
}

use super::gpu_types::RenderPassOptions;
use super::pose::{compute_camera_matrices, compute_posed_world_transforms};
use super::spring::SpringBoneSolver;

/// Per-frame camera, timing, and pass options for [`upload_scene_and_pose`].
#[derive(Clone, Copy)]
pub struct FrameUploadCtx {
    pub dt_s: f32,
    pub aspect: f32,
    pub opts: RenderPassOptions,
}

/// Target GPU buffers & solver state mutated during [`upload_scene_and_pose`].
pub struct SceneUploadTarget<'a> {
    pub queue: &'a wgpu::Queue,
    pub scene_buf: &'a wgpu::Buffer,
    pub asset: Option<&'a LoadedVrmAsset>,
    pub gpu_meshes: &'a [GpuMesh],
    pub solver: &'a mut SpringBoneSolver,
}

/// Uploads camera/lighting uniforms, steps `SpringBoneSolver`, uploads posed skin palettes, and returns world transforms.
pub fn upload_scene_and_pose(
    target: &mut SceneUploadTarget<'_>,
    state: &AppState,
    ctx: FrameUploadCtx,
) -> Vec<glam::Mat4> {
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
    target
        .queue
        .write_buffer(target.scene_buf, 0, bytemuck::bytes_of(&particle_scene));
    let Some(asset) = target.asset else {
        return Vec::new();
    };
    let base_world = compute_posed_world_transforms(asset, state, &[]);
    let springs =
        target
            .solver
            .step_with_groups(&base_world, &state.wind, &state.spring_groups, ctx.dt_s);
    let final_world = compute_posed_world_transforms(asset, state, &springs);
    let frame = MeshPaletteFrame {
        asset,
        world_transforms: &final_world,
        camera: cam,
        state,
        debug_view: ctx.opts.debug_view,
    };
    upload_mesh_palettes(target.queue, target.gpu_meshes, &frame);
    final_world
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};
    use vstrem_domain::AppState;

    use super::build_particle_scene;
    use crate::renderer::uniforms::CameraUniformInput;

    #[test]
    fn builds_particle_scene_uniforms_with_blend_alpha() {
        let state = AppState::default();
        let cam = CameraUniformInput {
            view_proj: Mat4::IDENTITY,
            eye: Vec3::new(0.0, 1.4, 1.6),
            target: Vec3::new(0.0, 1.35, 0.0),
        };
        let u = build_particle_scene(cam, &state);
        assert_eq!(u.base_color, [1.0; 4]);
        assert_eq!(u.shade_color, [0.6, 0.6, 0.7, 1.0]);
        assert_eq!(u.camera_pos, [0.0, 1.4, 1.6, 1.0]);
        assert!((u.uv_rot_alpha[2] + 1.0).abs() < f32::EPSILON);
        assert!((u.uv_rot_alpha[3] - 0.0).abs() < f32::EPSILON);
    }
}
