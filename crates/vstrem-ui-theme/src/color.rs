//! Pure CIELAB-derived color projections and 4-tier tonal surface hierarchy.

use vstrem_tokens::{LabColor, LinearSrgb, Srgb8, ThemePalette};

/// Resolved color carrying CIELAB source, linear sRGB (`wgpu`), and 8-bit sRGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeColor {
    /// Canonical CIELAB `L*a*b*` token.
    pub lab: LabColor,
    /// Linear sRGB for `wgpu` shaders and WCAG luminance.
    pub linear: LinearSrgb,
    /// Gamma-encoded 8-bit sRGB for UI rasterizers.
    pub srgb8: Srgb8,
}

impl ThemeColor {
    /// Projects a canonical [`LabColor`] into [`ThemeColor`].
    #[must_use]
    pub fn from_lab(lab: LabColor) -> Self {
        let linear = lab.to_linear_srgb();
        let srgb8 = linear.to_srgb8();
        Self { lab, linear, srgb8 }
    }

    /// Returns linear RGBA `[r, g, b, a]` for `wgpu` uniforms.
    #[must_use]
    pub const fn to_linear_rgba(self, alpha: f32) -> [f32; 4] {
        [
            self.linear.r,
            self.linear.g,
            self.linear.b,
            alpha.clamp(0.0, 1.0),
        ]
    }

    /// Returns 8-bit RGBA `[r, g, b, a]`.
    #[must_use]
    pub const fn to_srgba8(self, alpha: u8) -> [u8; 4] {
        [self.srgb8.r, self.srgb8.g, self.srgb8.b, alpha]
    }
}

/// Four-tier Solarized tonal surface hierarchy (zero drop shadows).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTonalSurfaces {
    /// Level 0: Main stage & Kitty TUI canvas (`Base03` dark / `Base3` light).
    pub level0_canvas: ThemeColor,
    /// Level 1: `NavRail` & Supporting Inspector (`Base02` dark / `Base2` light).
    pub level1_panel: ThemeColor,
    /// Level 2: Nested tonal module cards (`#0d404e` dark).
    pub level2_card: ThemeColor,
    /// Level 3: Floating toolbars & hovered VR targets (`#134b5b` dark).
    pub level3_floating: ThemeColor,
    /// Alpha transparency checkerboard tile A.
    pub checker_a: ThemeColor,
    /// Alpha transparency checkerboard tile B.
    pub checker_b: ThemeColor,
    /// Focused outline (`Base00`).
    pub outline: ThemeColor,
    /// Subtle `1px` card border & chip divider (`Base01`).
    pub outline_variant: ThemeColor,
}

/// Projects a [`ThemePalette`] into the 4-tier [`ResolvedTonalSurfaces`].
#[must_use]
pub fn resolve_tonal_surfaces(palette: &ThemePalette) -> ResolvedTonalSurfaces {
    ResolvedTonalSurfaces {
        level0_canvas: ThemeColor::from_lab(palette.surface),
        level1_panel: ThemeColor::from_lab(palette.surface_container),
        level2_card: ThemeColor::from_lab(palette.surface_container_high),
        level3_floating: ThemeColor::from_lab(palette.surface_container_highest),
        checker_a: ThemeColor::from_lab(palette.surface_alpha_checker_a),
        checker_b: ThemeColor::from_lab(palette.surface_alpha_checker_b),
        outline: ThemeColor::from_lab(palette.outline),
        outline_variant: ThemeColor::from_lab(palette.outline_variant),
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::PaletteTokens;

    use super::{ThemeColor, resolve_tonal_surfaces};

    #[test]
    fn dark_tonal_surfaces_increase_lightness_per_tier() -> Result<(), vstrem_tokens::TokenError> {
        let palettes = PaletteTokens::embedded()?;
        let dark = resolve_tonal_surfaces(&palettes.solarized_dark);
        assert!(dark.level0_canvas.lab.l() < dark.level1_panel.lab.l());
        assert!(dark.level1_panel.lab.l() < dark.level2_card.lab.l());
        assert!(dark.level2_card.lab.l() < dark.level3_floating.lab.l());

        let rgba = ThemeColor::from_lab(palettes.solarized_dark.primary).to_linear_rgba(0.35);
        assert!((rgba[3] - 0.35).abs() < f32::EPSILON);
        let srgba = dark.level0_canvas.to_srgba8(240);
        assert_eq!(srgba[3], 240);
        Ok(())
    }
}
