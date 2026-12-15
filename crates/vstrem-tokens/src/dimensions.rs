//! M3E density, spacing, radii, and Split-Stage dimensional tokens.

use serde::{Deserialize, Serialize};

use super::error::TokenError;
use super::motion_framing::{AspectRatioTokens, SpringTokens};

const EMBEDDED_DIMENSIONS_TOML: &str = include_str!("../../../tokens/m3e.dimensions.toml");

fn validate_non_negative(value: f32, field: &'static str) -> Result<(), TokenError> {
    if !value.is_finite() || value < 0.0 {
        return Err(TokenError::InvalidDimension(field));
    }
    Ok(())
}

fn validate_positive(value: f32, field: &'static str) -> Result<(), TokenError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(TokenError::InvalidDimension(field));
    }
    Ok(())
}

/// Interactive hit-target and pointer-stabilizer density metrics.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DensityTokens {
    /// Minimum interactive hit-target size in `dp` (`48dp` desktop, `64dp` VR).
    pub min_target_dp: f32,
    /// Default control height in `dp`.
    pub control_height_dp: f32,
    /// Minimum spacing gap between adjacent interactive controls in `dp`.
    pub gap_dp: f32,
    /// Pointer stabilization hysteresis deadzone in `dp` (`0dp` desktop, `8dp` VR).
    pub pointer_hysteresis_dp: f32,
}

impl DensityTokens {
    fn validate(self) -> Result<(), TokenError> {
        validate_positive(self.min_target_dp, "min_target_dp")?;
        validate_positive(self.control_height_dp, "control_height_dp")?;
        validate_positive(self.gap_dp, "gap_dp")?;
        validate_non_negative(self.pointer_hysteresis_dp, "pointer_hysteresis_dp")
    }
}

/// Desktop and VR Comfort density presets.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DensityScale {
    /// Desktop ergonomics (`48dp` minimum target).
    pub desktop: DensityTokens,
    /// VR Comfort ergonomics (`64dp` minimum target + `8dp` pointer hysteresis).
    pub vr_comfort: DensityTokens,
}

/// M3E spacing scale in `dp`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpacingScale {
    /// Extra-small spacing (`4dp`).
    pub xs: f32,
    /// Small spacing (`8dp`).
    pub sm: f32,
    /// Medium spacing (`12dp`).
    pub md: f32,
    /// Large spacing (`16dp`).
    pub lg: f32,
    /// Extra-large spacing (`24dp`).
    pub xl: f32,
    /// Double extra-large spacing (`32dp`).
    pub xxl: f32,
}

/// M3E corner radii for shape morphing (`squircle` -> `pill`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RadiiScale {
    /// Small corner radius (`8dp`).
    pub sm: f32,
    /// Resting interactive squircle radius (`16dp`).
    pub squircle: f32,
    /// Inner card / floating dock radius (`24dp`).
    pub card: f32,
    /// Active full pill radius (`9999dp`).
    pub pill: f32,
}

/// 3-column Split-Stage structural proportions in `dp`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SplitStageProportions {
    /// Left M3E Navigation Rail width (`96dp`).
    pub nav_rail_dp: f32,
    /// Middle-left Contextual Inspector Drawer width (`440dp`).
    pub inspector_dp: f32,
    /// Minimum width reserved for the permanent 3D Preview Stage (`640dp`).
    pub stage_min_dp: f32,
}

/// Complete M3E dimensional, spring, and aspect-ratio Single Source of Truth.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct M3eDimensions {
    /// Desktop and VR density tokens.
    pub density: DensityScale,
    /// Spacing scale tokens.
    pub spacing: SpacingScale,
    /// Corner radius tokens.
    pub radii: RadiiScale,
    /// 3-column Split-Stage proportions.
    pub split_stage: SplitStageProportions,
    /// Critically damped M3E motion springs.
    pub springs: SpringTokens,
    /// Camera framing aspect ratios.
    pub aspect_ratios: AspectRatioTokens,
}

impl M3eDimensions {
    /// Parses and validates an M3E dimensions TOML document.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError::InvalidToml`] on syntax/schema errors, or
    /// [`TokenError::InvalidDimension`] if any numeric invariant is violated.
    pub fn from_toml(source: &str) -> Result<Self, TokenError> {
        let dims: Self =
            toml::from_str(source).map_err(|err| TokenError::InvalidToml(err.to_string()))?;
        dims.validate()?;
        Ok(dims)
    }

    /// Loads and validates the embedded `tokens/m3e.dimensions.toml` SSOT.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError`] if the embedded TOML fails parsing or validation.
    pub fn embedded() -> Result<Self, TokenError> {
        Self::from_toml(EMBEDDED_DIMENSIONS_TOML)
    }

    fn validate(&self) -> Result<(), TokenError> {
        self.density.desktop.validate()?;
        self.density.vr_comfort.validate()?;
        self.springs.spatial_fast.validate()?;
        self.springs.spatial_default.validate()?;
        self.springs.effects.validate()?;
        self.aspect_ratios.widescreen_16_9.validate()?;
        self.aspect_ratios.vertical_9_16.validate()?;
        self.aspect_ratios.square_1_1.validate()?;
        self.aspect_ratios.classic_4_3.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::{DensityTokens, M3eDimensions};
    use crate::error::TokenError;

    #[test]
    fn rejects_invalid_density_and_toml() {
        let bad_target = DensityTokens {
            min_target_dp: 0.0,
            control_height_dp: 56.0,
            gap_dp: 12.0,
            pointer_hysteresis_dp: 0.0,
        };
        assert_eq!(
            bad_target.validate(),
            Err(TokenError::InvalidDimension("min_target_dp"))
        );

        let neg_hyst = DensityTokens {
            min_target_dp: 48.0,
            control_height_dp: 56.0,
            gap_dp: 12.0,
            pointer_hysteresis_dp: -0.5,
        };
        assert_eq!(
            neg_hyst.validate(),
            Err(TokenError::InvalidDimension("pointer_hysteresis_dp"))
        );

        assert!(matches!(
            M3eDimensions::from_toml("bad = ["),
            Err(TokenError::InvalidToml(_))
        ));

        let invalid_spring = super::EMBEDDED_DIMENSIONS_TOML.replace("1400.0", "0.0");
        assert_eq!(
            M3eDimensions::from_toml(&invalid_spring),
            Err(TokenError::InvalidDimension("stiffness"))
        );
    }
}
