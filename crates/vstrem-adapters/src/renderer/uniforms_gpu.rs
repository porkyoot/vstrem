//! GPU bone palette, morph weights, and instanced `StageFxSystem` particle structs.

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use vstrem_domain::{AppState, StageFxInstance};

use super::morph::MAX_MORPH_TARGETS;
use super::pose::MAX_SKIN_BONES;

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
    /// 384 scalar weights packed as 96 `vec4<f32>` lanes.
    pub weights: [[f32; 4]; MAX_MORPH_TARGETS / 4],
}

impl MorphWeightsUniform {
    /// Packs `MAX_MORPH_TARGETS` scalar weights into `vec4<f32>` registers.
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

/// Converts active `StageFxInstance` items from `AppState` into GPU [`ParticleInstance`] records.
#[must_use]
pub fn build_particle_instances(state: &AppState) -> Vec<ParticleInstance> {
    let app = &state.particle_preset.appearance;
    let max_ttl = (state.particle_preset.emission.lifetime_s * 1000.0).clamp(250.0, 10_000.0);
    state
        .stage_fx
        .active
        .iter()
        .map(|fx| particle_from_fx(fx, app, max_ttl))
        .collect()
}

fn particle_from_fx(
    fx: &StageFxInstance,
    app: &vstrem_domain::ParticleAppearanceModule,
    max_ttl_ms: f32,
) -> ParticleInstance {
    let rem = f32::from(u16::try_from(fx.ttl_ms).unwrap_or(u16::MAX));
    let life_t = (1.0 - (rem / max_ttl_ms)).clamp(0.0, 1.0);
    let alpha = (rem / 600.0).clamp(0.25, 0.96);
    let size_n = app
        .start_size
        .get()
        .mul_add(1.0 - life_t, app.end_size.get() * life_t);
    let radius = size_n.mul_add(0.08, 0.045);
    let lab = match app.color_mode {
        vstrem_domain::ParticleColorMode::Fixed(c) => c,
        vstrem_domain::ParticleColorMode::OverTime { start, end } => {
            let l = start.l().mul_add(1.0 - life_t, end.l() * life_t);
            let a = start.a().mul_add(1.0 - life_t, end.a() * life_t);
            let b = start.b().mul_add(1.0 - life_t, end.b() * life_t);
            vstrem_tokens::LabColor::new(l, a, b).unwrap_or(start)
        }
        vstrem_domain::ParticleColorMode::Random { a, b } => {
            if fx.id.is_multiple_of(2) {
                a
            } else {
                b
            }
        }
    };
    let lin = lab.to_linear_srgb();
    ParticleInstance {
        pos_size: [fx.position.x, fx.position.y, fx.position.z, radius],
        color: [lin.r * alpha, lin.g * alpha, lin.b * alpha, alpha],
    }
}

#[cfg(test)]
mod tests {
    use glam::Mat4;
    use vstrem_domain::AppState;

    use super::{BonePaletteUniform, MorphWeightsUniform, build_particle_instances};
    use crate::renderer::morph::MAX_MORPH_TARGETS;

    #[test]
    fn packs_bone_palette_and_morph_weights() {
        let palette = BonePaletteUniform::from_mats(&[Mat4::IDENTITY]);
        assert!((palette.matrices[0][0][0] - 1.0).abs() < f32::EPSILON);

        let mut weights = [0.0_f32; MAX_MORPH_TARGETS];
        weights[1] = 0.8;
        let packed = MorphWeightsUniform::from_weights(&weights);
        assert!((packed.weights[0][1] - 0.8).abs() < f32::EPSILON);
        assert!(build_particle_instances(&AppState::default()).is_empty());
    }
}
