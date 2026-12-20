//! Pure `MToon` cel-shading, grazing Rim Tip, and HDR emission parameters (`screen-11`).

use serde::{Deserialize, Serialize};

use super::primitives::{SignedUnitFloat, UnitFloat};

/// Material shading pipeline mode (`screen-11`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ShaderPipelineMode {
    /// Standard VRM `MToon 1.0` toon shader.
    #[default]
    MToon1,
    /// Stylized `LilToon`-inspired cel shading.
    LilToonStyle,
    /// Flat unlit shading.
    Unlit,
}

/// Pure `MToon` cel-shading, grazing Rim Tip, and HDR emission parameters (`screen-11`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MToonShaderParams {
    /// Active shading pipeline.
    pub pipeline: ShaderPipelineMode,
    /// Toon shadow step sharpness (`shade_toony` in `[0.0, 1.0]`).
    pub shade_toony: UnitFloat,
    /// Toon shadow shift (`shade_shift` in `[-1.0, 1.0]`).
    pub shade_shift: SignedUnitFloat,
    /// Rim contour intensity in `[0.0, 1.0]`.
    pub rim_intensity: UnitFloat,
    /// Fine-tip Fresnel grazing power normalized in `[0.0, 1.0]`.
    pub rim_fresnel_power: UnitFloat,
    /// Rim light lift bias in `[0.0, 1.0]`.
    pub rim_lift: UnitFloat,
    /// Silhouette outline width normalized in `[0.0, 1.0]`.
    pub outline_width: UnitFloat,
    /// HDR emissive glow multiplier (`>= 0.0`).
    pub emissive_multiplier: f32,
}

impl Default for MToonShaderParams {
    fn default() -> Self {
        Self {
            pipeline: ShaderPipelineMode::MToon1,
            shade_toony: UnitFloat::clamped(0.9),
            shade_shift: SignedUnitFloat::clamped(-0.1),
            rim_intensity: UnitFloat::clamped(0.5),
            rim_fresnel_power: UnitFloat::clamped(0.75),
            rim_lift: UnitFloat::clamped(0.2),
            outline_width: UnitFloat::clamped(0.15),
            emissive_multiplier: 1.0,
        }
    }
}

/// Visual style presets for `screen-11` (`MToon` shader inspector).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MToonShaderPreset {
    /// Crisp high-contrast anime cel shading.
    AnimeCel,
    /// Soft painterly pastel shading with gentle shadow ramp.
    SoftPastel,
    /// Strong grazing Fresnel rim contour for silhouette separation.
    BackRim,
    /// High-emission night-glow look with boosted HDR emissive multiplier.
    NightGlow,
}

impl MToonShaderPreset {
    /// All 4 canonical `screen-11` shader presets.
    pub const ALL: [Self; 4] = [
        Self::AnimeCel,
        Self::SoftPastel,
        Self::BackRim,
        Self::NightGlow,
    ];

    /// Returns `true` when `params` matches this preset within floating-point slider tolerance.
    #[must_use]
    pub fn matches_params(self, params: MToonShaderParams) -> bool {
        let target = self.to_params();
        let eps = 1e-3;
        target.pipeline == params.pipeline
            && (target.shade_toony.get() - params.shade_toony.get()).abs() <= eps
            && (target.shade_shift.get() - params.shade_shift.get()).abs() <= eps
            && (target.rim_intensity.get() - params.rim_intensity.get()).abs() <= eps
            && (target.rim_fresnel_power.get() - params.rim_fresnel_power.get()).abs() <= eps
            && (target.rim_lift.get() - params.rim_lift.get()).abs() <= eps
            && (target.outline_width.get() - params.outline_width.get()).abs() <= eps
            && (target.emissive_multiplier - params.emissive_multiplier).abs() <= eps
    }

    /// Materializes the preset into deterministic [`MToonShaderParams`].
    #[must_use]
    pub const fn to_params(self) -> MToonShaderParams {
        match self {
            Self::AnimeCel => MToonShaderParams {
                pipeline: ShaderPipelineMode::MToon1,
                shade_toony: UnitFloat::clamped(0.95),
                shade_shift: SignedUnitFloat::clamped(-0.1),
                rim_intensity: UnitFloat::clamped(0.35),
                rim_fresnel_power: UnitFloat::clamped(0.75),
                rim_lift: UnitFloat::clamped(0.1),
                outline_width: UnitFloat::clamped(0.2),
                emissive_multiplier: 1.0,
            },
            Self::SoftPastel => MToonShaderParams {
                pipeline: ShaderPipelineMode::LilToonStyle,
                shade_toony: UnitFloat::clamped(0.35),
                shade_shift: SignedUnitFloat::clamped(0.1),
                rim_intensity: UnitFloat::clamped(0.45),
                rim_fresnel_power: UnitFloat::clamped(0.45),
                rim_lift: UnitFloat::clamped(0.25),
                outline_width: UnitFloat::clamped(0.08),
                emissive_multiplier: 1.0,
            },
            Self::BackRim => MToonShaderParams {
                pipeline: ShaderPipelineMode::MToon1,
                shade_toony: UnitFloat::clamped(0.85),
                shade_shift: SignedUnitFloat::clamped(-0.15),
                rim_intensity: UnitFloat::clamped(0.95),
                rim_fresnel_power: UnitFloat::clamped(0.65),
                rim_lift: UnitFloat::clamped(0.35),
                outline_width: UnitFloat::clamped(0.15),
                emissive_multiplier: 1.1,
            },
            Self::NightGlow => MToonShaderParams {
                pipeline: ShaderPipelineMode::LilToonStyle,
                shade_toony: UnitFloat::clamped(0.75),
                shade_shift: SignedUnitFloat::clamped(-0.25),
                rim_intensity: UnitFloat::clamped(0.7),
                rim_fresnel_power: UnitFloat::clamped(0.55),
                rim_lift: UnitFloat::clamped(0.2),
                outline_width: UnitFloat::clamped(0.12),
                emissive_multiplier: 2.5,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MToonShaderParams, MToonShaderPreset, ShaderPipelineMode};

    #[test]
    fn default_mtoon_shader_params_and_presets_are_well_formed() {
        let mtoon = MToonShaderParams::default();
        assert_eq!(mtoon.pipeline, ShaderPipelineMode::MToon1);
        assert!((mtoon.shade_toony.get() - 0.9).abs() < f32::EPSILON);
        assert!((mtoon.shade_shift.get() - (-0.1)).abs() < f32::EPSILON);
        assert!((mtoon.rim_intensity.get() - 0.5).abs() < f32::EPSILON);
        assert!((mtoon.emissive_multiplier - 1.0).abs() < f32::EPSILON);

        let anime = MToonShaderPreset::AnimeCel.to_params();
        let pastel = MToonShaderPreset::SoftPastel.to_params();
        let rim = MToonShaderPreset::BackRim.to_params();
        let night = MToonShaderPreset::NightGlow.to_params();
        assert!(anime.shade_toony.get() > pastel.shade_toony.get());
        assert!(anime.shade_shift.get() < 0.0);
        assert_eq!(pastel.pipeline, ShaderPipelineMode::LilToonStyle);
        assert!(rim.rim_intensity.get() > anime.rim_intensity.get());
        assert!(rim.shade_shift.get() < 0.0);
        assert!(night.emissive_multiplier > 2.0);
        assert!(night.shade_shift.get() < 0.0);
    }

    #[test]
    fn matches_params_checks_every_field_within_epsilon() {
        for preset in MToonShaderPreset::ALL {
            let p = preset.to_params();
            assert!(preset.matches_params(p));
            for other in MToonShaderPreset::ALL {
                if other != preset {
                    assert!(!preset.matches_params(other.to_params()));
                }
            }
        }
        let base = MToonShaderPreset::AnimeCel.to_params();
        let mut d = base;
        d.pipeline = ShaderPipelineMode::Unlit;
        assert!(!MToonShaderPreset::AnimeCel.matches_params(d));
        let mut d = base;
        d.shade_toony = super::UnitFloat::clamped(base.shade_toony.get() - 0.002);
        assert!(!MToonShaderPreset::AnimeCel.matches_params(d));
        let mut d = base;
        d.shade_shift = super::SignedUnitFloat::clamped(base.shade_shift.get() + 0.002);
        assert!(!MToonShaderPreset::AnimeCel.matches_params(d));
        let mut d = base;
        d.rim_intensity = super::UnitFloat::clamped(base.rim_intensity.get() + 0.002);
        assert!(!MToonShaderPreset::AnimeCel.matches_params(d));
        let mut d = base;
        d.rim_fresnel_power = super::UnitFloat::clamped(base.rim_fresnel_power.get() - 0.002);
        assert!(!MToonShaderPreset::AnimeCel.matches_params(d));
        let mut d = base;
        d.rim_lift = super::UnitFloat::clamped(base.rim_lift.get() + 0.002);
        assert!(!MToonShaderPreset::AnimeCel.matches_params(d));
        let mut d = base;
        d.outline_width = super::UnitFloat::clamped(base.outline_width.get() - 0.002);
        assert!(!MToonShaderPreset::AnimeCel.matches_params(d));
        let mut d = base;
        d.emissive_multiplier = base.emissive_multiplier + 0.002;
        assert!(!MToonShaderPreset::AnimeCel.matches_params(d));
    }
}
