//! Single authorized `ThemeColor`/`LabColor` -> `egui::Color32` bridge (`single-egui-color32-bridge`).

use egui::Color32;
use vstrem_tokens::LabColor;
use vstrem_ui_theme::ThemeColor;

/// Converts a [`ThemeColor`] and normalized `[0.0, 1.0]` opacity into an unmultiplied [`Color32`].
#[must_use]
pub fn theme_color32(color: ThemeColor, opacity: f32) -> Color32 {
    let alpha = vstrem_tokens::f32_to_u8_round(opacity.clamp(0.0, 1.0) * 255.0);
    theme_color32_alpha(color, alpha)
}

/// Converts a [`ThemeColor`] and explicit `0..=255` alpha byte into an unmultiplied [`Color32`].
#[must_use]
pub fn theme_color32_alpha(color: ThemeColor, alpha: u8) -> Color32 {
    let [r, g, b, a] = color.to_srgba8(alpha);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Converts an opaque (`alpha = 255`) [`ThemeColor`] into [`Color32`].
#[must_use]
pub fn theme_color32_opaque(color: ThemeColor) -> Color32 {
    theme_color32_alpha(color, 255)
}

/// Converts an opaque perceptual CIELAB [`LabColor`] directly into [`Color32`].
#[must_use]
pub fn lab_color32(lab: LabColor) -> Color32 {
    theme_color32_opaque(ThemeColor::from_lab(lab))
}

/// Builds a pure white tint mask pixel with explicit `alpha` (`0..=255`) for rasterized icons.
#[must_use]
pub fn white_alpha_color32(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, alpha)
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{LabColor, TokenError};
    use vstrem_ui_theme::ThemeColor;

    use super::{
        lab_color32, theme_color32, theme_color32_alpha, theme_color32_opaque, white_alpha_color32,
    };

    #[test]
    fn converts_cielab_and_theme_colors_through_single_bridge() -> Result<(), TokenError> {
        let lab = LabColor::new(55.0, -25.0, 10.0)?;
        let tc = ThemeColor::from_lab(lab);
        let half = theme_color32(tc, 0.5);
        assert_eq!(half.a(), 128);
        assert_eq!(theme_color32_opaque(tc), lab_color32(lab));
        assert_eq!(theme_color32_alpha(tc, 64).a(), 64);
        assert_eq!(white_alpha_color32(200).a(), 200);
        Ok(())
    }
}
