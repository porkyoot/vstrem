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

#[cfg(test)]
mod tests {
    use super::{MToonShaderParams, ShaderPipelineMode};

    #[test]
    fn default_mtoon_shader_params_are_well_formed() {
        let mtoon = MToonShaderParams::default();
        assert_eq!(mtoon.pipeline, ShaderPipelineMode::MToon1);
        assert!((mtoon.shade_toony.get() - 0.9).abs() < f32::EPSILON);
        assert!((mtoon.shade_shift.get() - (-0.1)).abs() < f32::EPSILON);
        assert!((mtoon.rim_intensity.get() - 0.5).abs() < f32::EPSILON);
        assert!((mtoon.emissive_multiplier - 1.0).abs() < f32::EPSILON);
    }
}
