//! Chapter 00 Foundations showcase: Solarized CIELAB swatches, WCAG ratios, `Recursive` fonts, alpha checker.

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2};
use vstrem_tokens::{LabColor, contrast_ratio};
use vstrem_ui_theme::StyledTree;

use super::color_bridge::lab_color32;
use super::sdf_callback::SdfPaintCallback;
use super::sdf_shaders::SdfShaderKind;

struct SwatchSpec {
    name: &'static str,
    bg: LabColor,
    fg: LabColor,
}

fn to_color32(lab: LabColor) -> Color32 {
    lab_color32(lab)
}

const fn swatch(name: &'static str, bg: LabColor, fg: LabColor) -> SwatchSpec {
    SwatchSpec { name, bg, fg }
}

const fn palette_swatches(styled: &StyledTree) -> [SwatchSpec; 14] {
    let p = &styled.theme.palette;
    [
        swatch("surface", p.surface, p.on_surface),
        swatch(
            "surface_container_low",
            p.surface_container_low,
            p.on_surface,
        ),
        swatch("surface_container", p.surface_container, p.on_surface),
        swatch(
            "surface_container_high",
            p.surface_container_high,
            p.on_surface,
        ),
        swatch(
            "surface_container_highest",
            p.surface_container_highest,
            p.on_surface,
        ),
        swatch("primary", p.primary, p.on_primary),
        swatch(
            "primary_container",
            p.primary_container,
            p.on_primary_container,
        ),
        swatch("secondary", p.secondary, p.on_secondary),
        swatch(
            "secondary_container",
            p.secondary_container,
            p.on_secondary_container,
        ),
        swatch("tertiary", p.tertiary, p.on_tertiary),
        swatch(
            "tertiary_container",
            p.tertiary_container,
            p.on_tertiary_container,
        ),
        swatch("warning", p.warning, p.on_warning),
        swatch("error", p.error, p.on_error),
        swatch("outline", p.outline, p.surface),
    ]
}

fn paint_swatches(painter: &egui::Painter, bounds: Rect, styled: &StyledTree) -> f32 {
    let border_col = to_color32(styled.theme.palette.outline_variant);
    let card_w = 158.0_f32;
    let card_h = 62.0_f32;
    let gap = 8.0_f32;
    let avail_w = bounds.width().max(card_w);
    let cols =
        vstrem_tokens::f32_to_usize_round_clamped(((avail_w + gap) / (card_w + gap)).floor(), 7)
            .max(1);
    let mut bottom_y = bounds.min.y;

    for (idx, sw) in palette_swatches(styled).into_iter().enumerate() {
        let col = f32::from(u8::try_from(idx % cols).unwrap_or(0));
        let row = f32::from(u8::try_from(idx / cols).unwrap_or(0));
        let min = Pos2::new(
            col.mul_add(card_w + gap, bounds.min.x),
            row.mul_add(card_h + gap, bounds.min.y),
        );
        let rect = Rect::from_min_size(min, Vec2::new(card_w, card_h));
        bottom_y = bottom_y.max(rect.max.y);
        let ratio = contrast_ratio(sw.fg, sw.bg);
        painter.rect(
            rect,
            CornerRadius::same(12),
            to_color32(sw.bg),
            Stroke::new(1.0, border_col),
            StrokeKind::Inside,
        );
        let text = format!(
            "{}\nL*{:.1} a*{:.1} b*{:.1}\nWCAG {:.2}:1",
            sw.name,
            sw.bg.l(),
            sw.bg.a(),
            sw.bg.b(),
            ratio
        );
        painter.with_clip_rect(rect).text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::monospace(10.0),
            to_color32(sw.fg),
        );
    }
    bottom_y
}

fn paint_typography_and_checker(painter: &egui::Painter, origin: Pos2, styled: &StyledTree) {
    let on_surf = to_color32(styled.theme.palette.on_surface);
    let body = to_color32(styled.theme.palette.on_surface_body);
    let casual = format!(
        "Recursive Casual (MONO={:.1}, CASL={:.1})",
        styled.theme.ui_casual.mono, styled.theme.ui_casual.casl
    );
    let mono = format!(
        "Recursive Mono   (MONO={:.1}, CASL={:.1})  120 FPS | L*58.0 a*-35.0 b*-6.0",
        styled.theme.telemetry_mono.mono, styled.theme.telemetry_mono.casl
    );
    painter.text(
        Pos2::new(origin.x, origin.y + 12.0),
        Align2::LEFT_TOP,
        casual,
        FontId::proportional(16.0),
        on_surf,
    );
    painter.text(
        Pos2::new(origin.x, origin.y + 36.0),
        Align2::LEFT_TOP,
        mono,
        FontId::monospace(14.0),
        body,
    );
    let checker_rect =
        Rect::from_min_size(Pos2::new(origin.x, origin.y + 62.0), Vec2::new(220.0, 64.0));
    painter.add(
        SdfPaintCallback::new(SdfShaderKind::AlphaCheckerboard).into_paint_callback(checker_rect),
    );
}

/// Renders Solarized CIELAB `L*a*b*` swatches with WCAG contrast ratios, `Recursive` specimens, and alpha checker.
pub fn paint_foundations_showcase(ui: &mut Ui, styled: &StyledTree) {
    let bounds = ui.max_rect().shrink(12.0);
    let painter = ui.painter();
    let bottom_y = paint_swatches(painter, bounds, styled);
    paint_typography_and_checker(painter, Pos2::new(bounds.min.x, bottom_y), styled);
}

#[cfg(test)]
mod tests {
    use egui::Context;
    use vstrem_domain::ThemeMode;
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{IconButton, IconGlyph, InteractionState, LayoutNode, WidgetId};
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::paint_foundations_showcase;

    #[test]
    fn renders_foundations_swatches_and_checker_headlessly()
    -> Result<(), Box<dyn std::error::Error>> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let node = LayoutNode::IconButton(IconButton {
            id: WidgetId(1),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: InteractionState::Resting,
        });
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedLight, &palettes, &dims);
        let styled = StyledTree::from_layout(&node, theme, &dims);
        let ctx = Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            paint_foundations_showcase(ui, &styled);
        });
        assert_ne!(output.shapes.len(), 0);
        output.textures_delta.clear();
        Ok(())
    }
}
