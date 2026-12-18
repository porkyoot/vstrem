//! Chapter 00 Foundations showcase: Solarized CIELAB swatches, WCAG ratios, `Recursive` fonts, alpha checker.

use egui::{Color32, CornerRadius, FontId, RichText, Stroke, StrokeKind, Ui, Vec2};
use vstrem_tokens::{LabColor, contrast_ratio};
use vstrem_ui_theme::{StyledTree, ThemeColor};

use super::sdf_callback::SdfPaintCallback;
use super::sdf_shaders::SdfShaderKind;

struct SwatchSpec {
    name: &'static str,
    bg: LabColor,
    fg: LabColor,
}

fn to_color32(lab: LabColor) -> Color32 {
    let [r, g, b, a] = ThemeColor::from_lab(lab).to_srgba8(255);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

const fn palette_swatches(styled: &StyledTree) -> [SwatchSpec; 14] {
    let p = &styled.theme.palette;
    [
        SwatchSpec {
            name: "surface",
            bg: p.surface,
            fg: p.on_surface,
        },
        SwatchSpec {
            name: "surface_container_low",
            bg: p.surface_container_low,
            fg: p.on_surface,
        },
        SwatchSpec {
            name: "surface_container",
            bg: p.surface_container,
            fg: p.on_surface,
        },
        SwatchSpec {
            name: "surface_container_high",
            bg: p.surface_container_high,
            fg: p.on_surface,
        },
        SwatchSpec {
            name: "surface_container_highest",
            bg: p.surface_container_highest,
            fg: p.on_surface,
        },
        SwatchSpec {
            name: "primary",
            bg: p.primary,
            fg: p.on_primary,
        },
        SwatchSpec {
            name: "primary_container",
            bg: p.primary_container,
            fg: p.on_primary_container,
        },
        SwatchSpec {
            name: "secondary",
            bg: p.secondary,
            fg: p.on_secondary,
        },
        SwatchSpec {
            name: "secondary_container",
            bg: p.secondary_container,
            fg: p.on_secondary_container,
        },
        SwatchSpec {
            name: "tertiary",
            bg: p.tertiary,
            fg: p.on_tertiary,
        },
        SwatchSpec {
            name: "tertiary_container",
            bg: p.tertiary_container,
            fg: p.on_tertiary_container,
        },
        SwatchSpec {
            name: "warning",
            bg: p.warning,
            fg: p.on_warning,
        },
        SwatchSpec {
            name: "error",
            bg: p.error,
            fg: p.on_error,
        },
        SwatchSpec {
            name: "outline",
            bg: p.outline,
            fg: p.surface,
        },
    ]
}

fn paint_swatches(ui: &mut Ui, styled: &StyledTree) {
    let border_col = to_color32(styled.theme.palette.outline_variant);
    ui.horizontal_wrapped(|ui| {
        for sw in palette_swatches(styled) {
            let ratio = contrast_ratio(sw.fg, sw.bg);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(158.0, 62.0), egui::Sense::hover());
            ui.painter().rect(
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
            ui.painter().with_clip_rect(rect).text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                text,
                FontId::monospace(10.0),
                to_color32(sw.fg),
            );
        }
    });
}

fn paint_typography_and_checker(ui: &mut Ui, styled: &StyledTree) {
    let on_surf = to_color32(styled.theme.palette.on_surface);
    let body = to_color32(styled.theme.palette.on_surface_body);
    ui.add_space(12.0);
    ui.label(
        RichText::new(format!(
            "Recursive Casual (MONO={:.1}, CASL={:.1})",
            styled.theme.ui_casual.mono, styled.theme.ui_casual.casl
        ))
        .font(FontId::proportional(16.0))
        .color(on_surf),
    );
    ui.label(
        RichText::new(format!(
            "Recursive Mono   (MONO={:.1}, CASL={:.1})  120 FPS | L*58.0 a*-35.0 b*-6.0",
            styled.theme.telemetry_mono.mono, styled.theme.telemetry_mono.casl
        ))
        .font(FontId::monospace(14.0))
        .color(body),
    );
    ui.add_space(8.0);
    let (checker_rect, _) = ui.allocate_exact_size(Vec2::new(220.0, 64.0), egui::Sense::hover());
    ui.painter().add(
        SdfPaintCallback {
            kind: SdfShaderKind::AlphaCheckerboard,
        }
        .into_paint_callback(checker_rect),
    );
}

/// Renders Solarized CIELAB `L*a*b*` swatches with WCAG contrast ratios, `Recursive` specimens, and alpha checker.
pub fn paint_foundations_showcase(ui: &mut Ui, styled: &StyledTree) {
    paint_swatches(ui, styled);
    paint_typography_and_checker(ui, styled);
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
