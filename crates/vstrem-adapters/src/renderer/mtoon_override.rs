//! Studio `MToon` shader override resolution for offscreen VRM rendering.

use vstrem_domain::{MToonShaderParams, ShaderPipelineMode};

use crate::vrm::MToonMaterialParams;

struct ToonShadingFactors {
    toony: f32,
    shift: f32,
    gi_eq: f32,
}

fn resolve_studio_rim_color(base: [f32; 3], rim_scale: f32) -> [f32; 3] {
    if base.iter().any(|&c| c > 1e-4) {
        let s = rim_scale * 2.0;
        [
            (base[0] * s).clamp(0.0, 2.0),
            (base[1] * s).clamp(0.0, 2.0),
            (base[2] * s).clamp(0.0, 2.0),
        ]
    } else {
        [rim_scale, rim_scale, rim_scale]
    }
}

/// Applies Studio `MToonShaderParams` overrides on top of base VRM material parameters.
#[must_use]
pub(super) fn apply_studio_mtoon_overrides(
    base: MToonMaterialParams,
    studio: &MToonShaderParams,
) -> MToonMaterialParams {
    let mult = if studio.emissive_multiplier.is_finite() {
        studio.emissive_multiplier.max(0.0)
    } else {
        1.0
    };
    let factors = match studio.pipeline {
        ShaderPipelineMode::Unlit => ToonShadingFactors {
            toony: 0.0,
            shift: 1.0,
            gi_eq: 1.0,
        },
        ShaderPipelineMode::LilToonStyle => ToonShadingFactors {
            toony: studio.shade_toony.get().mul_add(0.85, 0.15).clamp(0.0, 1.0),
            shift: studio.shade_shift.get(),
            gi_eq: (base.gi_equalization * 0.5).clamp(0.0, 1.0),
        },
        ShaderPipelineMode::MToon1 => ToonShadingFactors {
            toony: studio.shade_toony.get(),
            shift: studio.shade_shift.get(),
            gi_eq: base.gi_equalization,
        },
    };
    let rim_scale = studio.rim_intensity.get();
    MToonMaterialParams {
        shading_toony: factors.toony,
        shading_shift: factors.shift,
        gi_equalization: factors.gi_eq,
        rim_color: resolve_studio_rim_color(base.rim_color, rim_scale),
        rim_fresnel_power: (studio.rim_fresnel_power.get() * 10.0).max(0.01),
        rim_lift: studio.rim_lift.get(),
        rim_lighting_mix: (base.rim_lighting_mix * rim_scale * 2.0).clamp(0.0, 1.0),
        outline_width: if studio.pipeline == ShaderPipelineMode::Unlit {
            0.0
        } else {
            studio.outline_width.get()
        },
        emissive_factor: [
            base.emissive_factor[0] * mult,
            base.emissive_factor[1] * mult,
            base.emissive_factor[2] * mult,
        ],
        ..base
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppState, ShaderPipelineMode, UnitFloat};

    use super::apply_studio_mtoon_overrides;
    use crate::vrm::MToonMaterialParams;

    #[test]
    fn applies_unlit_and_clamps_rim_and_emissive() {
        let base = MToonMaterialParams {
            emissive_factor: [0.5, 0.25, 1.0],
            rim_lighting_mix: 0.8,
            gi_equalization: 0.3,
            ..MToonMaterialParams::default()
        };
        let mut studio = AppState::default().mtoon;
        studio.pipeline = ShaderPipelineMode::Unlit;
        studio.emissive_multiplier = f32::NAN;
        studio.rim_fresnel_power = UnitFloat::ZERO;
        studio.rim_intensity = UnitFloat::ONE;
        let unlit = apply_studio_mtoon_overrides(base, &studio);
        assert!((unlit.shading_toony - 0.0).abs() < f32::EPSILON);
        assert!((unlit.shading_shift - 1.0).abs() < f32::EPSILON);
        assert!((unlit.gi_equalization - 1.0).abs() < f32::EPSILON);
        assert!((unlit.rim_fresnel_power - 0.01).abs() < f32::EPSILON);
        assert!((unlit.rim_lighting_mix - 1.0).abs() < f32::EPSILON);
        assert_eq!(unlit.emissive_factor, [0.5, 0.25, 1.0]);
    }
}
