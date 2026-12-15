//! `bytemuck` GPU uniform, vertex, bone palette, and particle instance structs.

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use vstrem_domain::{AppState, LightingState, StageFxInstance};
use vstrem_tokens::LabColor;

use super::morph::MAX_MORPH_TARGETS;
use super::pose::MAX_SKIN_BONES;
use crate::vrm::VrmVertex;

/// GPU vertex layout matching the VRM `MToon` WGSL shader.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct GpuVertex {
    /// Local bind-pose position.
    pub position: [f32; 3],
    /// Local bind-pose normal.
    pub normal: [f32; 3],
    /// Texture coordinates.
    pub uv: [f32; 2],
    /// Four skin joint indices.
    pub joints: [u32; 4],
    /// Four skin joint weights.
    pub weights: [f32; 4],
}

impl From<&VrmVertex> for GpuVertex {
    fn from(v: &VrmVertex) -> Self {
        Self {
            position: v.position,
            normal: v.normal,
            uv: v.uv,
            joints: v.joints,
            weights: v.weights,
        }
    }
}

/// Camera and CIELAB->LinearSrgb 3-point + ambient lighting uniform block.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct SceneUniforms {
    /// Combined camera projection * view matrix.
    pub view_proj: [[f32; 4]; 4],
    /// World-space camera eye position (`w = 1.0`).
    pub camera_pos: [f32; 4],
    /// Ambient linear RGB + intensity in `w`.
    pub ambient_color: [f32; 4],
    /// Key light world direction (`w = intensity`).
    pub key_dir_intensity: [f32; 4],
    /// Key light linear RGB (`w = 1.0`).
    pub key_color: [f32; 4],
    /// Rim light world direction (`w = intensity`).
    pub rim_dir_intensity: [f32; 4],
    /// Rim light linear RGB (`w = 1.0`).
    pub rim_color: [f32; 4],
    /// Mesh base color RGBA.
    pub base_color: [f32; 4],
    /// Mesh `MToon` shade color RGBA.
    pub shade_color: [f32; 4],
    /// Morph metadata: `[vertex_count, target_count, 0, 0]`.
    pub morph_meta: [u32; 4],
}

/// GPU bone skinning matrix palette (`MAX_SKIN_BONES` 4x4 matrices).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct BonePaletteUniform {
    /// Column-major skinning matrices.
    pub matrices: [[[f32; 4]; 4]; MAX_SKIN_BONES],
}

impl BonePaletteUniform {
    /// Packs a slice of [`Mat4`] skinning matrices into the GPU uniform array.
    #[must_use]
    pub fn from_mats(mats: &[Mat4]) -> Self {
        let mut out = [[[0.0_f32; 4]; 4]; MAX_SKIN_BONES];
        let identity = Mat4::IDENTITY.to_cols_array_2d();
        for (slot, dst) in out.iter_mut().enumerate() {
            *dst = mats.get(slot).map_or(identity, Mat4::to_cols_array_2d);
        }
        Self { matrices: out }
    }
}

/// GPU morph target weights uniform (`MAX_MORPH_TARGETS` packed into `vec4<f32>`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct MorphWeightsUniform {
    /// 64 scalar weights packed as 16 `vec4<f32>` lanes.
    pub weights: [[f32; 4]; MAX_MORPH_TARGETS / 4],
}

impl MorphWeightsUniform {
    /// Packs 64 scalar weights into 16 `vec4<f32>` registers.
    #[must_use]
    pub fn from_weights(src: &[f32; MAX_MORPH_TARGETS]) -> Self {
        let mut packed = [[0.0_f32; 4]; MAX_MORPH_TARGETS / 4];
        for (chunk_idx, dst) in packed.iter_mut().enumerate() {
            let base = chunk_idx * 4;
            *dst = [src[base], src[base + 1], src[base + 2], src[base + 3]];
        }
        Self { weights: packed }
    }
}

/// Instanced particle record for autonomous `StageFxSystem` billboards.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct ParticleInstance {
    /// World-space particle center (`w = radius`).
    pub pos_size: [f32; 4],
    /// Linear sRGB tint with premultiplied alpha.
    pub color: [f32; 4],
}

/// Camera view-projection and eye position input for [`build_scene_uniforms`].
#[derive(Debug, Clone, Copy)]
pub struct CameraUniformInput {
    /// Combined projection * view matrix.
    pub view_proj: Mat4,
    /// World-space camera eye position.
    pub eye: glam::Vec3,
}

/// Material base and shade RGBA colors for [`build_scene_uniforms`].
#[derive(Debug, Clone, Copy)]
pub struct MaterialUniformInput {
    /// Diffuse base color RGBA.
    pub base_color: [f32; 4],
    /// `MToon` shadow shade color RGBA.
    pub shade_color: [f32; 4],
}

fn lab_to_linear_vec4(lab: LabColor, w: f32) -> [f32; 4] {
    let lin = lab.to_linear_srgb();
    [lin.r, lin.g, lin.b, w]
}

/// Builds [`SceneUniforms`] from [`AppState`] lighting, camera matrices, and material colors.
#[must_use]
pub fn build_scene_uniforms(
    camera: CameraUniformInput,
    lighting: &LightingState,
    material: MaterialUniformInput,
) -> SceneUniforms {
    let key_dir = lighting.key_light.direction.normalize_or_zero();
    let rim_dir = lighting.rim_light.direction.normalize_or_zero();
    SceneUniforms {
        view_proj: camera.view_proj.to_cols_array_2d(),
        camera_pos: [camera.eye.x, camera.eye.y, camera.eye.z, 1.0],
        ambient_color: lab_to_linear_vec4(lighting.ambient_color, lighting.ambient_intensity.get()),
        key_dir_intensity: [
            key_dir.x,
            key_dir.y,
            key_dir.z,
            lighting.key_light.intensity.get(),
        ],
        key_color: lab_to_linear_vec4(lighting.key_light.color, 1.0),
        rim_dir_intensity: [
            rim_dir.x,
            rim_dir.y,
            rim_dir.z,
            lighting.rim_light.intensity.get(),
        ],
        rim_color: lab_to_linear_vec4(lighting.rim_light.color, 1.0),
        base_color: material.base_color,
        shade_color: material.shade_color,
        morph_meta: [0, 0, 0, 0],
    }
}

/// Converts active `StageFxInstance` items from `AppState` into GPU [`ParticleInstance`] records.
#[must_use]
pub fn build_particle_instances(state: &AppState) -> Vec<ParticleInstance> {
    state.stage_fx.active.iter().map(particle_from_fx).collect()
}

fn particle_from_fx(fx: &StageFxInstance) -> ParticleInstance {
    let alpha = (f32::from(u16::try_from(fx.ttl_ms).unwrap_or(1_000)) / 1_000.0).clamp(0.15, 0.95);
    let lin = fx.tint.to_linear_srgb();
    ParticleInstance {
        pos_size: [fx.position.x, fx.position.y, fx.position.z, 0.045],
        color: [lin.r * alpha, lin.g * alpha, lin.b * alpha, alpha],
    }
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};
    use vstrem_domain::AppState;

    use super::{
        BonePaletteUniform, CameraUniformInput, MaterialUniformInput, MorphWeightsUniform,
        build_particle_instances, build_scene_uniforms,
    };
    use crate::renderer::morph::MAX_MORPH_TARGETS;

    #[test]
    fn packs_scene_bone_and_morph_uniforms_cleanly() {
        let state = AppState::default();
        let u = build_scene_uniforms(
            CameraUniformInput {
                view_proj: Mat4::IDENTITY,
                eye: Vec3::new(0.0, 1.4, 1.6),
            },
            &state.lighting,
            MaterialUniformInput {
                base_color: [1.0; 4],
                shade_color: [0.5; 4],
            },
        );
        assert!(u.ambient_color[3] > 0.0);
        assert!(u.key_dir_intensity[3] > 0.0);

        let palette = BonePaletteUniform::from_mats(&[Mat4::IDENTITY]);
        assert!((palette.matrices[0][0][0] - 1.0).abs() < f32::EPSILON);

        let mut weights = [0.0_f32; MAX_MORPH_TARGETS];
        weights[1] = 0.8;
        let packed = MorphWeightsUniform::from_weights(&weights);
        assert!((packed.weights[0][1] - 0.8).abs() < f32::EPSILON);

        assert!(build_particle_instances(&state).is_empty());
    }
}
