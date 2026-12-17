//! M3E spacing, corner radii, and Split-Stage layout proportion tokens.

use serde::{Deserialize, Serialize};

use super::error::TokenError;

pub fn validate_non_negative(value: f32, field: &'static str) -> Result<(), TokenError> {
    if !value.is_finite() || value < 0.0 {
        return Err(TokenError::InvalidDimension(field));
    }
    Ok(())
}

pub fn validate_positive(value: f32, field: &'static str) -> Result<(), TokenError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(TokenError::InvalidDimension(field));
    }
    Ok(())
}

/// M3E spacing scale in `px`/`dp` on an `8px` grid aligned with `DESIGN.md`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpacingScale {
    /// Base spatial grid unit (`8px`).
    pub grid_unit: f32,
    /// Micro gap (`4px`).
    pub micro_gap: f32,
    /// Split-cut segmented chip gap (`3px`).
    pub split_chip_gap: f32,
    /// Related label + control "Best Friends" spacing (`8px`).
    pub friend_tight: f32,
    /// Intra-card sibling control spacing (`16px`).
    pub friend_group: f32,
    /// Inter-card & HUD safe margin (`24px`).
    pub section_gap: f32,
}

impl SpacingScale {
    pub(crate) fn validate(self) -> Result<(), TokenError> {
        validate_positive(self.grid_unit, "grid_unit")?;
        validate_positive(self.micro_gap, "micro_gap")?;
        validate_positive(self.split_chip_gap, "split_chip_gap")?;
        validate_positive(self.friend_tight, "friend_tight")?;
        validate_positive(self.friend_group, "friend_group")?;
        validate_positive(self.section_gap, "section_gap")
    }
}

/// M3E Expressive corner radii (`0px` .. `9999px`) aligned with `DESIGN.md`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RadiiScale {
    /// Sharp zero corner radius (`0px`).
    pub corner_none: f32,
    /// Inner seam radius for connected button groups & segmented chips (`6px`).
    pub corner_inner_split: f32,
    /// M3 Expressive pressed squircle morph target (`14px`).
    pub corner_pressed_morph: f32,
    /// VRM & Prop preview thumbnail radius (`18px`).
    pub corner_thumbnail: f32,
    /// Floating Picture-in-Picture Live Monitor radius (`20px`).
    pub corner_pip: f32,
    /// Inspector panel & Bento organism card radius (`24px`).
    pub corner_card: f32,
    /// Full pill radius for buttons, toolbars, sliders & chips (`9999px`).
    pub corner_pill: f32,
}

impl RadiiScale {
    pub(crate) fn validate(self) -> Result<(), TokenError> {
        validate_non_negative(self.corner_none, "corner_none")?;
        validate_positive(self.corner_inner_split, "corner_inner_split")?;
        validate_positive(self.corner_pressed_morph, "corner_pressed_morph")?;
        validate_positive(self.corner_thumbnail, "corner_thumbnail")?;
        validate_positive(self.corner_pip, "corner_pip")?;
        validate_positive(self.corner_card, "corner_card")?;
        validate_positive(self.corner_pill, "corner_pill")
    }
}

/// Shell & Split-Stage structural proportions aligned with `DESIGN.md`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SplitStageProportions {
    /// Mandatory minimum interactive height for VR raycasting (`56px`).
    pub vr_min_hit_target: f32,
    /// Elevated floating toolbar height (`64px`).
    pub floating_toolbar_height: f32,
    /// Far-left M3 Navigation Rail width (`88px`).
    pub nav_rail_width: f32,
    /// Compact Supporting Inspector width (`320px`, Live Studio).
    pub inspector_width_compact: f32,
    /// Standard Supporting Inspector width (`430px`, Staged & System views).
    pub inspector_width_standard: f32,
    /// Minimum width reserved for the right stage workspace (`640px`).
    pub stage_min_dp: f32,
}

impl SplitStageProportions {
    pub(crate) fn validate(self) -> Result<(), TokenError> {
        validate_positive(self.vr_min_hit_target, "vr_min_hit_target")?;
        validate_positive(self.floating_toolbar_height, "floating_toolbar_height")?;
        validate_positive(self.nav_rail_width, "nav_rail_width")?;
        validate_positive(self.inspector_width_compact, "inspector_width_compact")?;
        validate_positive(self.inspector_width_standard, "inspector_width_standard")?;
        validate_positive(self.stage_min_dp, "stage_min_dp")
    }
}

#[cfg(test)]
mod tests {
    use super::{RadiiScale, SpacingScale, SplitStageProportions};
    use crate::error::TokenError;

    #[test]
    fn scale_validators_reject_invalid_values() {
        let bad_spacing = SpacingScale {
            grid_unit: 0.0,
            micro_gap: 4.0,
            split_chip_gap: 3.0,
            friend_tight: 8.0,
            friend_group: 16.0,
            section_gap: 24.0,
        };
        assert_eq!(
            bad_spacing.validate(),
            Err(TokenError::InvalidDimension("grid_unit"))
        );

        let bad_radii = RadiiScale {
            corner_none: -1.0,
            corner_inner_split: 6.0,
            corner_pressed_morph: 14.0,
            corner_thumbnail: 18.0,
            corner_pip: 20.0,
            corner_card: 24.0,
            corner_pill: 9999.0,
        };
        assert_eq!(
            bad_radii.validate(),
            Err(TokenError::InvalidDimension("corner_none"))
        );

        let bad_stage = SplitStageProportions {
            vr_min_hit_target: 56.0,
            floating_toolbar_height: 64.0,
            nav_rail_width: 0.0,
            inspector_width_compact: 320.0,
            inspector_width_standard: 430.0,
            stage_min_dp: 640.0,
        };
        assert_eq!(
            bad_stage.validate(),
            Err(TokenError::InvalidDimension("nav_rail_width"))
        );
    }
}
