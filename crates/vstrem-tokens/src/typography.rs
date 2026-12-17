//! Single-font variable typography tokens (`Recursive` CASL + MONO) aligned with `DESIGN.md`.

use serde::{Deserialize, Serialize};

use super::error::TokenError;

/// Variable font axis profile for `Recursive` (`MONO`, `CASL`, `CRSV`, `slnt`) and weights.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RecursiveAxisProfile {
    /// Monospace axis (`0.0` proportional UI, `1.0` tabular telemetry/TUI).
    pub mono: f32,
    /// Casual axis (`1.0` rounded expressive UI, `0.5` technical telemetry).
    pub casl: f32,
    /// Cursive axis (`0.5` default).
    pub crsv: f32,
    /// Slant axis in degrees (`0.0` upright).
    pub slnt: f32,
    /// Regular font weight (e.g. `450`).
    pub weight_regular: u16,
    /// Medium / semibold font weight (e.g. `550` or `600`).
    pub weight_medium: u16,
    /// Bold font weight (e.g. `700`).
    pub weight_bold: u16,
}

impl RecursiveAxisProfile {
    /// Validates axis bounds and monotonic font weights.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError::InvalidDimension`] if any axis or weight invariant is violated.
    pub fn validate(self) -> Result<(), TokenError> {
        let unit_axes = [
            (self.mono, "mono"),
            (self.casl, "casl"),
            (self.crsv, "crsv"),
        ];
        for (val, name) in unit_axes {
            if !val.is_finite() || !(0.0..=1.0).contains(&val) {
                return Err(TokenError::InvalidDimension(name));
            }
        }
        if !self.slnt.is_finite() {
            return Err(TokenError::InvalidDimension("slnt"));
        }
        if self.weight_regular == 0
            || self.weight_medium < self.weight_regular
            || self.weight_bold < self.weight_medium
        {
            return Err(TokenError::InvalidDimension("font_weight"));
        }
        Ok(())
    }
}

/// Single typographic scale entry (`size_px`, `line_height_px`, `tracking_em`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TextStyleSpec {
    /// Font size in pixels (`> 0`).
    pub size_px: f32,
    /// Line height in pixels (`>= size_px`).
    pub line_height_px: f32,
    /// Letter tracking in `em` (finite).
    pub tracking_em: f32,
}

impl TextStyleSpec {
    /// Validates positive font size, line height, and finite tracking.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError::InvalidDimension`] if any metric is out of range.
    pub fn validate(self) -> Result<(), TokenError> {
        if !self.size_px.is_finite() || self.size_px <= 0.0 {
            return Err(TokenError::InvalidDimension("size_px"));
        }
        if !self.line_height_px.is_finite() || self.line_height_px < self.size_px {
            return Err(TokenError::InvalidDimension("line_height_px"));
        }
        if !self.tracking_em.is_finite() {
            return Err(TokenError::InvalidDimension("tracking_em"));
        }
        Ok(())
    }
}

/// Five canonical typographic scales from `DESIGN.md`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TypographyScale {
    /// Headline medium (`24px` / `32px`).
    pub headline_medium: TextStyleSpec,
    /// Title medium (`18px` / `24px`).
    pub title_medium: TextStyleSpec,
    /// Body large (`16px` / `24px`).
    pub body_large: TextStyleSpec,
    /// Label large (`15px` / `20px`).
    pub label_large: TextStyleSpec,
    /// Monospace metric (`14px` / `20px`).
    pub mono_metric: TextStyleSpec,
}

impl TypographyScale {
    /// Validates all five canonical typographic scale entries.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError::InvalidDimension`] if any scale entry is invalid.
    pub fn validate(self) -> Result<(), TokenError> {
        self.headline_medium.validate()?;
        self.title_medium.validate()?;
        self.body_large.validate()?;
        self.label_large.validate()?;
        self.mono_metric.validate()
    }
}

/// Complete single-font variable typography SSOT (`Recursive`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypographyTokens {
    /// Primary variable font family (`"Recursive"`).
    pub font_family_primary: String,
    /// Friendly proportional UI profile (`MONO=0.0, CASL=1.0`).
    pub ui_casual: RecursiveAxisProfile,
    /// Tabular telemetry & Kitty TUI profile (`MONO=1.0, CASL=0.5`).
    pub telemetry_mono: RecursiveAxisProfile,
    /// Five-tier typographic scale.
    pub scale: TypographyScale,
}

impl TypographyTokens {
    /// Validates the font family name, variable axis profiles, and typographic scale.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError::InvalidDimension`] if any typography token is invalid.
    pub fn validate(&self) -> Result<(), TokenError> {
        if self.font_family_primary.trim().is_empty() {
            return Err(TokenError::InvalidDimension("font_family_primary"));
        }
        self.ui_casual.validate()?;
        self.telemetry_mono.validate()?;
        self.scale.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::RecursiveAxisProfile;
    use crate::error::TokenError;

    fn sample_profile() -> RecursiveAxisProfile {
        RecursiveAxisProfile {
            mono: 0.0,
            casl: 1.0,
            crsv: 0.5,
            slnt: 0.0,
            weight_regular: 450,
            weight_medium: 550,
            weight_bold: 700,
        }
    }

    #[test]
    fn validates_recursive_axis_profile_bounds() -> Result<(), TokenError> {
        let profile = sample_profile();
        profile.validate()?;

        let mut bad_mono = profile;
        bad_mono.mono = 1.5;
        assert_eq!(
            bad_mono.validate(),
            Err(TokenError::InvalidDimension("mono"))
        );

        let mut bad_slnt = profile;
        bad_slnt.slnt = f32::NAN;
        assert_eq!(
            bad_slnt.validate(),
            Err(TokenError::InvalidDimension("slnt"))
        );

        let mut bad_weight = profile;
        bad_weight.weight_bold = 400;
        assert_eq!(
            bad_weight.validate(),
            Err(TokenError::InvalidDimension("font_weight"))
        );

        let mut zero_weight = profile;
        zero_weight.weight_regular = 0;
        assert_eq!(
            zero_weight.validate(),
            Err(TokenError::InvalidDimension("font_weight"))
        );

        let mut bad_med = profile;
        bad_med.weight_medium = 400;
        assert_eq!(
            bad_med.validate(),
            Err(TokenError::InvalidDimension("font_weight"))
        );

        let equal_weights = RecursiveAxisProfile {
            weight_regular: 500,
            weight_medium: 500,
            weight_bold: 500,
            ..profile
        };
        equal_weights.validate()?;
        Ok(())
    }
}
