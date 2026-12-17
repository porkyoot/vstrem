//! M3E density and root dimensional SSOT loader (`tokens/m3e.dimensions.toml`).

use serde::{Deserialize, Serialize};

use super::error::TokenError;
use super::motion_framing::{AspectRatioTokens, SpringTokens};
use super::scales::{
    RadiiScale, SpacingScale, SplitStageProportions, validate_non_negative, validate_positive,
};
use super::typography::TypographyTokens;

const EMBEDDED_DIMENSIONS_TOML: &str = include_str!("../../../tokens/m3e.dimensions.toml");

/// Interactive hit-target and pointer-stabilizer density metrics.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DensityTokens {
    /// Minimum interactive hit-target size in `dp` (`56dp` VR-safe minimum).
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
    /// Desktop ergonomics.
    pub desktop: DensityTokens,
    /// VR Comfort ergonomics (`8dp` pointer hysteresis).
    pub vr_comfort: DensityTokens,
}

/// Complete M3E dimensional, typography, spring, and aspect-ratio Single Source of Truth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct M3eDimensions {
    /// Desktop and VR density tokens.
    pub density: DensityScale,
    /// `8px`-grid spacing scale tokens.
    pub spacing: SpacingScale,
    /// Expressive corner radius tokens.
    pub radii: RadiiScale,
    /// Shell & Split-Stage proportions.
    pub split_stage: SplitStageProportions,
    /// Single-font variable `Recursive` typography tokens.
    pub typography: TypographyTokens,
    /// Expressive M3E motion springs.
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
        self.spacing.validate()?;
        self.radii.validate()?;
        self.split_stage.validate()?;
        self.typography.validate()?;
        self.springs.validate()?;
        self.aspect_ratios.validate()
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
            gap_dp: 8.0,
            pointer_hysteresis_dp: 0.0,
        };
        assert_eq!(
            bad_target.validate(),
            Err(TokenError::InvalidDimension("min_target_dp"))
        );

        let neg_hyst = DensityTokens {
            min_target_dp: 56.0,
            control_height_dp: 56.0,
            gap_dp: 8.0,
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

        let invalid_spring = super::EMBEDDED_DIMENSIONS_TOML.replace("420.0", "0.0");
        assert_eq!(
            M3eDimensions::from_toml(&invalid_spring),
            Err(TokenError::InvalidDimension("stiffness"))
        );
    }
}
