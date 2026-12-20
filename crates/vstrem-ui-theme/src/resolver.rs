//! Pure `ResolvedTheme` and `StyledTree` projection from `LayoutNode` + `vstrem-tokens`.

use std::collections::BTreeMap;

use vstrem_domain::ThemeMode;
use vstrem_tokens::{M3eDimensions, PaletteTokens, RecursiveAxisProfile, ThemePalette};
use vstrem_ui_layout::{LayoutNode, SurfaceRole, WidgetId};

use super::color::{ResolvedTonalSurfaces, resolve_tonal_surfaces};
use super::node_styles::{StyleCtx, style_atom, style_molecule, style_organism};
use super::state_style::{FontRole, ResolvedWidgetStyle, resolve_font_axis, resolve_surface_style};

/// Complete resolved Solarized theme (Dark or Light) ready for the `ui_painter`.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedTheme {
    /// Active theme mode (`SolarizedDark` / `SolarizedLight`).
    pub mode: ThemeMode,
    /// Underlying CIELAB palette.
    pub palette: ThemePalette,
    /// 4-tier tonal surface hierarchy.
    pub surfaces: ResolvedTonalSurfaces,
    /// Friendly proportional UI font profile.
    pub ui_casual: RecursiveAxisProfile,
    /// Tabular telemetry & Kitty TUI font profile.
    pub telemetry_mono: RecursiveAxisProfile,
}

impl ResolvedTheme {
    /// Resolves a [`ThemeMode`] from [`PaletteTokens`] and [`M3eDimensions`].
    #[must_use]
    pub fn resolve(mode: ThemeMode, palettes: &PaletteTokens, dims: &M3eDimensions) -> Self {
        let palette = match mode {
            ThemeMode::SolarizedDark => palettes.solarized_dark,
            ThemeMode::SolarizedLight => palettes.solarized_light,
        };
        Self {
            mode,
            palette,
            surfaces: resolve_tonal_surfaces(&palette),
            ui_casual: resolve_font_axis(dims, FontRole::UiCasual),
            telemetry_mono: resolve_font_axis(dims, FontRole::TelemetryMono),
        }
    }
}

/// Styled projection of a [`LayoutNode`] tree mapping every [`WidgetId`] to its [`ResolvedWidgetStyle`].
#[derive(Debug, Clone, PartialEq)]
pub struct StyledTree {
    /// Active resolved theme.
    pub theme: ResolvedTheme,
    /// Per-widget resolved visual styles keyed by [`WidgetId`].
    pub styles: BTreeMap<WidgetId, ResolvedWidgetStyle>,
}

impl StyledTree {
    /// Builds a [`StyledTree`] by projecting `theme` onto every node in `root`.
    #[must_use]
    pub fn from_layout(root: &LayoutNode, theme: ResolvedTheme, dims: &M3eDimensions) -> Self {
        let mut styles = BTreeMap::new();
        collect_styles(root, &theme.palette, dims, &mut styles);
        Self { theme, styles }
    }

    /// Returns the Level 0 canvas background color for this styled tree.
    #[must_use]
    pub const fn canvas_color(&self) -> super::color::ThemeColor {
        self.theme.surfaces.level0_canvas
    }

    /// Applies live M3E spring press-morphing (`pill -> corner_pressed_morph`) for `id`.
    pub fn apply_press_morph(&mut self, id: WidgetId, press_t: f32, dims: &M3eDimensions) {
        if !press_t.is_finite() || press_t <= 0.0 {
            return;
        }
        if let Some(style) = self.styles.get_mut(&id) {
            let pill_r = dims.density.vr_comfort.min_target_dp * 0.5;
            let pressed_r = dims.radii.corner_pressed_morph;
            let t = press_t.clamp(0.0, 1.25);
            style.corner_radius_px = (pressed_r - pill_r).mul_add(t, pill_r).max(6.0);
        }
    }
}

fn collect_styles(
    node: &LayoutNode,
    palette: &ThemePalette,
    dims: &M3eDimensions,
    out: &mut BTreeMap<WidgetId, ResolvedWidgetStyle>,
) {
    match node {
        LayoutNode::Container {
            id,
            surface,
            children,
            ..
        }
        | LayoutNode::Box {
            id,
            surface,
            children,
            ..
        } => {
            out.insert(*id, resolve_surface_style(palette, dims, *surface));
            for child in children {
                collect_styles(child, palette, dims, out);
            }
        }
        LayoutNode::TonalInspectorCard(card) => {
            out.insert(
                card.id,
                resolve_surface_style(palette, dims, SurfaceRole::InspectorCard),
            );
            for child in &card.children {
                collect_styles(child, palette, dims, out);
            }
        }
        _ => {
            let ctx = StyleCtx { palette, dims };
            if let Some((id, style)) = style_atom(node, &ctx)
                .or_else(|| style_molecule(node, &ctx))
                .or_else(|| style_organism(node, &ctx))
            {
                out.insert(id, style);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::ThemeMode;
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{IconButton, IconGlyph, InteractionState, LayoutNode, WidgetId};

    use super::{ResolvedTheme, StyledTree};

    #[test]
    fn resolves_dark_and_light_themes_and_styled_tree() -> Result<(), vstrem_tokens::TokenError> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let dark = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &palettes, &dims);
        let light = ResolvedTheme::resolve(ThemeMode::SolarizedLight, &palettes, &dims);
        assert!(dark.surfaces.level0_canvas.lab.l() < light.surfaces.level0_canvas.lab.l());

        let node = LayoutNode::IconButton(IconButton {
            id: WidgetId(42),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: InteractionState::VrFocused,
        });
        let mut styled = StyledTree::from_layout(&node, dark, &dims);
        let entry = styled.styles.get(&WidgetId(42));
        assert!(entry.is_some());
        assert!(entry.is_some_and(|s| s.focus_halo.is_some()));

        let before_r = styled.styles[&WidgetId(42)].corner_radius_px;
        styled.apply_press_morph(WidgetId(42), 0.0, &dims);
        styled.apply_press_morph(WidgetId(42), f32::NAN, &dims);
        assert!((styled.styles[&WidgetId(42)].corner_radius_px - before_r).abs() < f32::EPSILON);

        styled.apply_press_morph(WidgetId(42), 0.5, &dims);
        assert!((styled.styles[&WidgetId(42)].corner_radius_px - 21.0).abs() < 0.01);
        styled.apply_press_morph(WidgetId(42), 1.0, &dims);
        assert!(
            (styled.styles[&WidgetId(42)].corner_radius_px - dims.radii.corner_pressed_morph).abs()
                < 0.01
        );
        Ok(())
    }
}
