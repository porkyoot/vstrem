//! `bytemuck` GPU vertex and `MToon` scene uniform structs.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use vstrem_domain::{LightingState, ShaderDebugView};
use vstrem_tokens::LabColor;

pub use super::uniforms_gpu::{
    BonePaletteUniform, MorphWeightsUniform, ParticleInstance, build_particle_instances,
};
use crate::vrm::{MToonMaterialParams, MaterialAlphaMode, UvTransform, VrmVertex};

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

/// Camera, CIELAB 3-point lighting, and `MToon` 1.0 material uniform block.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct SceneUniforms {
    /// Combined camera projection * view matrix.
    pub view_proj: [[f32; 4]; 4],
    /// World-space camera eye position (`w = 1.0`).
    pub camera_pos: [f32; 4],
    /// World-space camera right basis vector (`w = 0.0`, used for `MatCap`).
    pub cam_right: [f32; 4],
    /// World-space camera up basis vector (`w = 0.0`, used for `MatCap`).
    pub cam_up: [f32; 4],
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
    /// Emissive linear RGB factor (`w = 0.0`).
    pub emissive_factor: [f32; 4],
    /// `MToon` shading params `[toony, shift, gi_equalization, 0.0]`.
    pub mtoon_params: [f32; 4],
    /// `MToon` parametric rim RGB color (`w = 0.0`).
    pub mtoon_rim_color: [f32; 4],
    /// `MToon` parametric rim params `[fresnel_power, lift, lighting_mix, 0.0]`.
    pub mtoon_rim_params: [f32; 4],
    /// `MToon` `MatCap` RGB multiplier (`w = 0.0`).
    pub matcap_factor: [f32; 4],
    /// UV transform `[scale_u, scale_v, offset_u, offset_v]`.
    pub uv_transform: [f32; 4],
    /// UV rotation & alpha mode `[cos_rot, sin_rot, alpha_cutoff, opaque_flag]`.
    pub uv_rot_alpha: [f32; 4],
    /// Morph metadata: `[vertex_count, target_count, 0, 0]`.
    pub morph_meta: [u32; 4],
}

/// Camera view-projection and eye/target input for [`build_scene_uniforms`].
#[derive(Debug, Clone, Copy)]
pub struct CameraUniformInput {
    /// Combined projection * view matrix.
    pub view_proj: Mat4,
    /// World-space camera eye position.
    pub eye: Vec3,
    /// World-space camera look-at target (for view-space `MatCap` basis).
    pub target: Vec3,
}

/// Material colors, `MToon` parameters, UV transform, and alpha mode for [`build_scene_uniforms`].
#[derive(Debug, Clone, Copy)]
pub struct MaterialUniformInput {
    /// Diffuse base color RGBA.
    pub base_color: [f32; 4],
    /// `MToon` shadow shade color RGBA.
    pub shade_color: [f32; 4],
    /// Full `MToon` 1.0 / 0.x shading parameters.
    pub mtoon: MToonMaterialParams,
    /// Active UV texture transform (`KHR_texture_transform` + `textureTransformBinds`).
    pub uv_transform: UvTransform,
    /// glTF 2.0 / VRM 1.0 alpha blending mode.
    pub alpha_mode: MaterialAlphaMode,
    /// Diagnostic viewport isolation mode (`FullRender`, `IsolateRim`, `IsolateShadow`).
    pub debug_view: ShaderDebugView,
    /// Forces flat unlit shading (zero directional toon gradient).
    pub unlit: bool,
}

fn lab_to_linear_vec4(lab: LabColor, w: f32) -> [f32; 4] {
    let lin = lab.to_linear_srgb();
    [lin.r, lin.g, lin.b, w]
}

const fn pad_rgb(rgb: [f32; 3]) -> [f32; 4] {
    [rgb[0], rgb[1], rgb[2], 0.0]
}

fn camera_matcap_basis(eye: Vec3, target: Vec3) -> ([f32; 4], [f32; 4]) {
    let fwd = (target - eye).normalize_or_zero();
    let right = fwd.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(fwd).normalize_or_zero();
    ([right.x, right.y, right.z, 0.0], [up.x, up.y, up.z, 0.0])
}

fn pack_uv_rot_alpha(uv: UvTransform, alpha_mode: MaterialAlphaMode) -> [f32; 4] {
    let (cutoff, opaque) = match alpha_mode {
        MaterialAlphaMode::Opaque => (-1.0, 1.0),
        MaterialAlphaMode::Mask { cutoff } => (cutoff.clamp(0.0, 1.0), 0.0),
        MaterialAlphaMode::Blend => (-1.0, 0.0),
    };
    [uv.rotation.cos(), uv.rotation.sin(), cutoff, opaque]
}

const fn pack_mtoon_params(mt: MToonMaterialParams, debug_view: ShaderDebugView) -> [f32; 4] {
    let debug_mode = match debug_view {
        ShaderDebugView::FullRender => 0.0,
        ShaderDebugView::IsolateRim => 1.0,
        ShaderDebugView::IsolateShadow => 2.0,
    };
    [
        mt.shading_toony,
        mt.shading_shift,
        mt.gi_equalization,
        debug_mode,
    ]
}

fn pack_light_dir(light: &vstrem_domain::ThreePointLight) -> [f32; 4] {
    let dir = light.direction.normalize_or_zero();
    [dir.x, dir.y, dir.z, light.intensity.get()]
}

const fn pack_rim_color_outline(mt: MToonMaterialParams) -> [f32; 4] {
    [
        mt.rim_color[0],
        mt.rim_color[1],
        mt.rim_color[2],
        mt.outline_width.clamp(0.0, 1.0),
    ]
}

/// Builds [`SceneUniforms`] from [`LightingState`], camera matrices, and `MToon` material inputs.
#[must_use]
pub fn build_scene_uniforms(
    camera: CameraUniformInput,
    lighting: &LightingState,
    material: MaterialUniformInput,
) -> SceneUniforms {
    let (cam_right, cam_up) = camera_matcap_basis(camera.eye, camera.target);
    let mt = material.mtoon;
    let uv = material.uv_transform;
    let unlit_flag = if material.unlit { 1.0 } else { 0.0 };
    let eff_ambient = vstrem_core::lighting::effective_ambient(lighting);
    SceneUniforms {
        view_proj: camera.view_proj.to_cols_array_2d(),
        camera_pos: [camera.eye.x, camera.eye.y, camera.eye.z, 1.0],
        cam_right,
        cam_up,
        ambient_color: lab_to_linear_vec4(eff_ambient, lighting.ambient_intensity.get()),
        key_dir_intensity: pack_light_dir(&lighting.key_light),
        key_color: lab_to_linear_vec4(lighting.key_light.color, 1.0),
        rim_dir_intensity: pack_light_dir(&lighting.rim_light),
        rim_color: lab_to_linear_vec4(lighting.rim_light.color, 1.0),
        base_color: material.base_color,
        shade_color: material.shade_color,
        emissive_factor: pad_rgb(mt.emissive_factor),
        mtoon_params: pack_mtoon_params(mt, material.debug_view),
        mtoon_rim_color: pack_rim_color_outline(mt),
        mtoon_rim_params: [
            mt.rim_fresnel_power,
            mt.rim_lift,
            mt.rim_lighting_mix,
            unlit_flag,
        ],
        matcap_factor: pad_rgb(mt.matcap_factor),
        uv_transform: [uv.scale[0], uv.scale[1], uv.offset[0], uv.offset[1]],
        uv_rot_alpha: pack_uv_rot_alpha(uv, material.alpha_mode),
        morph_meta: [0, 0, 0, 0],
    }
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};
    use vstrem_domain::AppState;

    use super::{CameraUniformInput, MaterialUniformInput, build_scene_uniforms};
    use crate::vrm::{MToonMaterialParams, MaterialAlphaMode, UvTransform};

    #[test]
    fn packs_scene_and_mtoon_uniforms_cleanly() {
        let state = AppState::default();
        let u = build_scene_uniforms(
            CameraUniformInput {
                view_proj: Mat4::IDENTITY,
                eye: Vec3::new(0.0, 1.4, 1.6),
                target: Vec3::new(0.0, 1.35, 0.0),
            },
            &state.lighting,
            MaterialUniformInput {
                base_color: [1.0; 4],
                shade_color: [0.5; 4],
                mtoon: MToonMaterialParams::default(),
                uv_transform: UvTransform::default(),
                alpha_mode: MaterialAlphaMode::Opaque,
                debug_view: vstrem_domain::ShaderDebugView::FullRender,
                unlit: false,
            },
        );
        assert!(u.ambient_color[3] > 0.0);
        assert!(u.key_dir_intensity[3] > 0.0);
        assert!((u.mtoon_params[0] - 0.9).abs() < f32::EPSILON);
    }
}
