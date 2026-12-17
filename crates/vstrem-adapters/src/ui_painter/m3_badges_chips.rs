//! Authentic Material Design 3 Expressive Anchored Badges and Filter/Input/Assist Chips.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_tokens::{LabColor, ThemePalette};
use vstrem_ui_layout::{AnchoredBadge, IconGlyph, M3ChipKind, MaterialChip};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::{draw_focus_halo, draw_vector_icon};
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::telemetry_badge::draw_m3_badge_overlay;

/// Paints an M3 icon/navigation destination with an optional anchored badge overlay.
pub fn paint_anchored_badge(
    painter: &egui::Painter,
    rect: Rect,
    item: &AnchoredBadge,
    frame: &PaintFrame<'_>,
) {
    let palette = &frame.styled.theme.palette;
    let icon_center = Pos2::new(rect.center().x, rect.min.y + 24.0);
    if item.selected {
        let pill = Rect::from_center_size(icon_center, Vec2::new(56.0, 32.0));
        painter.rect_filled(
            pill,
            CornerRadius::same(16),
            to_color32(ThemeColor::from_lab(palette.secondary_container), 1.0),
        );
    }
    let icon_col = if item.selected {
        palette.on_secondary_container
    } else {
        palette.on_surface_variant
    };
    draw_vector_icon(
        painter,
        icon_center,
        item.icon,
        to_color32(ThemeColor::from_lab(icon_col), 1.0),
    );
    if let Some(ref badge) = item.badge {
        let anchor = Pos2::new(icon_center.x + 12.0, icon_center.y - 9.0);
        draw_m3_badge_overlay(painter, anchor, badge, palette);
    }
    let label_col = if item.selected {
        palette.on_surface
    } else {
        palette.on_surface_variant
    };
    painter.with_clip_rect(rect).text(
        Pos2::new(rect.center().x, rect.max.y - 12.0),
        Align2::CENTER_CENTER,
        frame.localizer.get(item.label),
        FontId::proportional(11.0),
        to_color32(ThemeColor::from_lab(label_col), 1.0),
    );
}

/// Visual emphasis mode for M3 tonal pills (chips and connected button segments).
#[derive(Clone, Copy)]
pub enum PillTone {
    /// Selected tonal fill (`secondary_container`).
    Selected,
    /// Unselected flat chip (`surface_container_low` + `outline`).
    UnselectedFlat,
    /// Unselected elevated connected segment (`surface_container_high` + `outline_variant`).
    UnselectedElevated,
}

/// Tonal fill, ink, and border stroke resolved for an M3 chip or connected segment.
pub struct TonalPillStyle {
    /// Background surface CIELAB color.
    pub fill: LabColor,
    /// Foreground text/icon CIELAB color.
    pub ink: LabColor,
    /// Optional border stroke.
    pub stroke: Stroke,
}

/// Resolves M3 tonal pill styling for selected vs unselected chips and connected segments.
pub fn tonal_pill_style(tone: PillTone, palette: &ThemePalette) -> TonalPillStyle {
    match tone {
        PillTone::Selected => TonalPillStyle {
            fill: palette.secondary_container,
            ink: palette.on_secondary_container,
            stroke: Stroke::NONE,
        },
        PillTone::UnselectedElevated => TonalPillStyle {
            fill: palette.surface_container_high,
            ink: palette.on_surface,
            stroke: Stroke::new(
                1.0,
                to_color32(ThemeColor::from_lab(palette.outline_variant), 1.0),
            ),
        },
        PillTone::UnselectedFlat => TonalPillStyle {
            fill: palette.surface_container_low,
            ink: palette.on_surface_variant,
            stroke: Stroke::new(1.0, to_color32(ThemeColor::from_lab(palette.outline), 1.0)),
        },
    }
}

const fn chip_tone(selected: bool) -> PillTone {
    if selected {
        PillTone::Selected
    } else {
        PillTone::UnselectedFlat
    }
}

fn chip_text_span(
    painter: &egui::Painter,
    pill: Rect,
    chip: &MaterialChip,
    fg: egui::Color32,
) -> Rect {
    let leading = if chip.selected && chip.kind == M3ChipKind::Filter {
        Some(IconGlyph::Check)
    } else {
        chip.icon
    };
    let left = leading.map_or(pill.min.x + 14.0, |glyph| {
        draw_vector_icon(
            painter,
            Pos2::new(pill.min.x + 16.0, pill.center().y),
            glyph,
            fg,
        );
        pill.min.x + 30.0
    });
    let right = if chip.kind == M3ChipKind::Input {
        draw_vector_icon(
            painter,
            Pos2::new(pill.max.x - 16.0, pill.center().y),
            IconGlyph::Discard,
            fg,
        );
        pill.max.x - 28.0
    } else {
        pill.max.x - 12.0
    };
    Rect::from_min_max(
        Pos2::new(left, pill.min.y),
        Pos2::new(right.max(left + 8.0), pill.max.y),
    )
}

fn paint_chip_content(
    painter: &egui::Painter,
    pill: Rect,
    chip: &MaterialChip,
    frame: &PaintFrame<'_>,
) {
    let cols = tonal_pill_style(chip_tone(chip.selected), &frame.styled.theme.palette);
    let fg = to_color32(ThemeColor::from_lab(cols.ink), 1.0);
    let text_rect = chip_text_span(painter, pill, chip, fg);
    painter.with_clip_rect(text_rect).text(
        Pos2::new(text_rect.min.x, pill.center().y),
        Align2::LEFT_CENTER,
        frame.localizer.get(chip.label),
        FontId::proportional(13.0),
        fg,
    );
}

/// Paints an M3 Expressive Filter / Input / Assist Chip (`36px` visual pill inside `56px` hit box).
pub fn paint_material_chip(
    painter: &egui::Painter,
    rect: Rect,
    chip: &MaterialChip,
    frame: &PaintFrame<'_>,
) {
    let palette = &frame.styled.theme.palette;
    let Some(style) = frame.styled.styles.get(&chip.id) else {
        return;
    };
    let pill = Rect::from_center_size(rect.center(), Vec2::new(rect.width() - 4.0, 36.0));
    let rounding = CornerRadius::same(8);
    let cols = tonal_pill_style(chip_tone(chip.selected), palette);
    painter.rect(
        pill,
        rounding,
        to_color32(ThemeColor::from_lab(cols.fill), style.opacity),
        cols.stroke,
        StrokeKind::Inside,
    );
    draw_focus_halo(painter, pill, rounding, style);
    paint_chip_content(painter, pill, chip, frame);
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2};
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::M3BadgeKind;
    use vstrem_ui_theme::ResolvedTheme;

    use super::{PillTone, TonalPillStyle, draw_m3_badge_overlay, tonal_pill_style};

    #[test]
    fn draws_small_and_large_m3_badges_headlessly() -> Result<(), vstrem_tokens::TokenError> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let sel: TonalPillStyle = tonal_pill_style(PillTone::Selected, &theme.palette);
        let unsel = tonal_pill_style(PillTone::UnselectedElevated, &theme.palette);
        assert_ne!(sel.fill, unsel.fill);
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_m3_badge_overlay(
                ui.painter(),
                Pos2::new(20.0, 20.0),
                &M3BadgeKind::SmallDot,
                &theme.palette,
            );
            draw_m3_badge_overlay(
                ui.painter(),
                Pos2::new(50.0, 20.0),
                &M3BadgeKind::LargeCount("99+".to_owned()),
                &theme.palette,
            );
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        Ok(())
    }
}
