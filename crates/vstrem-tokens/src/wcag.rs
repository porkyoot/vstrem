//! WCAG 2.2 relative luminance, contrast ratio, and theme validation.

use super::error::TokenError;
use super::lab::LabColor;
use super::theme_palette::ThemePalette;

/// Minimum WCAG 2.2 AA contrast ratio for normal text (`4.5:1`).
pub const WCAG_AA_TEXT_MIN: f32 = 4.5;

/// Minimum WCAG 2.2 AA contrast ratio for UI components and focus indicators (`3.0:1`).
pub const WCAG_AA_UI_MIN: f32 = 3.0;

struct ContrastCheck {
    pair: &'static str,
    fg: LabColor,
    bg: LabColor,
    minimum: f32,
}

impl ContrastCheck {
    const fn new(pair: &'static str, fg: LabColor, bg: LabColor, minimum: f32) -> Self {
        Self {
            pair,
            fg,
            bg,
            minimum,
        }
    }
}

/// Computes WCAG 2.2 relative luminance for a CIELAB color in `[0.0, 1.0]`.
#[must_use]
pub fn relative_luminance(color: LabColor) -> f32 {
    color.to_linear_srgb().relative_luminance()
}

/// Computes the symmetric WCAG 2.2 contrast ratio between two CIELAB colors in `[1.0, 21.0]`.
#[must_use]
pub fn contrast_ratio(lhs: LabColor, rhs: LabColor) -> f32 {
    let l1 = relative_luminance(lhs);
    let l2 = relative_luminance(rhs);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

const fn surface_text_checks(p: &ThemePalette) -> [ContrastCheck; 6] {
    [
        ContrastCheck::new(
            "on_surface/surface",
            p.on_surface,
            p.surface,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_surface_body/surface",
            p.on_surface_body,
            p.surface,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_surface_variant/surface",
            p.on_surface_variant,
            p.surface,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_surface/surface_container",
            p.on_surface,
            p.surface_container,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_surface_body/surface_container",
            p.on_surface_body,
            p.surface_container,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_surface_variant/surface_container",
            p.on_surface_variant,
            p.surface_container,
            WCAG_AA_UI_MIN,
        ),
    ]
}

const fn accent_text_checks(p: &ThemePalette) -> [ContrastCheck; 8] {
    [
        ContrastCheck::new(
            "on_primary/primary",
            p.on_primary,
            p.primary,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_primary_container/primary_container",
            p.on_primary_container,
            p.primary_container,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_secondary/secondary",
            p.on_secondary,
            p.secondary,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_secondary_container/secondary_container",
            p.on_secondary_container,
            p.secondary_container,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_tertiary/tertiary",
            p.on_tertiary,
            p.tertiary,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_tertiary_container/tertiary_container",
            p.on_tertiary_container,
            p.tertiary_container,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new(
            "on_warning/warning",
            p.on_warning,
            p.warning,
            WCAG_AA_TEXT_MIN,
        ),
        ContrastCheck::new("on_error/error", p.on_error, p.error, WCAG_AA_TEXT_MIN),
    ]
}

const fn ui_checks(p: &ThemePalette) -> [ContrastCheck; 5] {
    [
        ContrastCheck::new("primary/surface", p.primary, p.surface, WCAG_AA_UI_MIN),
        ContrastCheck::new(
            "primary/surface_container",
            p.primary,
            p.surface_container,
            WCAG_AA_UI_MIN,
        ),
        ContrastCheck::new("secondary/surface", p.secondary, p.surface, WCAG_AA_UI_MIN),
        ContrastCheck::new("tertiary/surface", p.tertiary, p.surface, WCAG_AA_UI_MIN),
        ContrastCheck::new("outline/surface", p.outline, p.surface, WCAG_AA_UI_MIN),
    ]
}

fn verify_checks(checks: &[ContrastCheck]) -> Result<(), TokenError> {
    for check in checks {
        let ratio = contrast_ratio(check.fg, check.bg);
        if ratio < check.minimum {
            return Err(TokenError::InsufficientContrast {
                pair: check.pair,
                ratio,
                minimum: check.minimum,
            });
        }
    }
    Ok(())
}

/// Validates all semantic text (`>= 4.5:1`) and UI/focus (`>= 3.0:1`) pairs of a theme.
///
/// # Errors
///
/// Returns [`TokenError::InsufficientContrast`] on the first semantic pair that falls
/// below its required WCAG 2.2 AA threshold.
pub fn validate_theme_wcag(palette: &ThemePalette) -> Result<(), TokenError> {
    verify_checks(&surface_text_checks(palette))?;
    verify_checks(&accent_text_checks(palette))?;
    verify_checks(&ui_checks(palette))
}

#[cfg(test)]
mod tests {
    use super::{ContrastCheck, WCAG_AA_TEXT_MIN, WCAG_AA_UI_MIN, contrast_ratio, verify_checks};
    use crate::error::TokenError;
    use crate::lab::LabColor;

    #[test]
    fn contrast_ratio_handles_ordered_and_reversed_inputs() -> Result<(), TokenError> {
        let dark = LabColor::new(15.0, 0.0, 0.0)?;
        let light = LabColor::new(92.0, 0.0, 0.0)?;
        let forward = contrast_ratio(light, dark);
        let reverse = contrast_ratio(dark, light);
        assert!(forward > 10.0);
        assert!((forward - reverse).abs() < 1e-6);
        assert!((WCAG_AA_TEXT_MIN - 4.5).abs() < f32::EPSILON);
        assert!((WCAG_AA_UI_MIN - 3.0).abs() < f32::EPSILON);
        verify_checks(&[ContrastCheck::new("exact", light, dark, forward)])?;
        Ok(())
    }
}
