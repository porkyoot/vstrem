//! Telemetry status badge pill painter (status dot + label + monospace readout pill).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_i18n::FluentValue;
use vstrem_tokens::ThemePalette;
use vstrem_ui_layout::{M3BadgeKind, TelemetryBadge};
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;

/// Draws an anchored M3 small dot (`8px`) or large count pill (`16px`) at `anchor`.
pub fn draw_m3_badge_overlay(
    painter: &egui::Painter,
    anchor: Pos2,
    kind: &M3BadgeKind,
    palette: &ThemePalette,
) {
    let fill_col = to_color32(ThemeColor::from_lab(palette.error), 1.0);
    let ink_col = to_color32(ThemeColor::from_lab(palette.on_error), 1.0);
    let cutout = to_color32(ThemeColor::from_lab(palette.surface_container), 1.0);
    match kind {
        M3BadgeKind::SmallDot => {
            painter.circle_filled(anchor, 6.0, cutout);
            painter.circle_filled(anchor, 4.0, fill_col);
        }
        M3BadgeKind::LargeCount(text) => {
            let chars = u16::try_from(text.chars().count().clamp(1, 4)).unwrap_or(1);
            let width = f32::from(chars).mul_add(6.5, 10.0).max(18.0);
            let pill = Rect::from_center_size(anchor, Vec2::new(width, 16.0));
            painter.rect_filled(pill.expand(2.0), CornerRadius::same(10), cutout);
            painter.rect_filled(pill, CornerRadius::same(8), fill_col);
            painter.text(
                pill.center(),
                Align2::CENTER_CENTER,
                text,
                FontId::monospace(9.5),
                ink_col,
            );
        }
    }
}

fn paint_badge_shell(painter: &egui::Painter, rect: Rect, active: bool, palette: &ThemePalette) {
    let bg = if active {
        palette.surface_container_high
    } else {
        palette.surface_container
    };
    let dot_col = if active {
        palette.secondary
    } else {
        palette.tertiary
    };
    let outline = to_color32(ThemeColor::from_lab(palette.outline_variant), 1.0);
    painter.rect(
        rect,
        CornerRadius::same(28),
        to_color32(ThemeColor::from_lab(bg), 1.0),
        Stroke::new(1.0, outline),
        StrokeKind::Inside,
    );
    let dot_pos = Pos2::new(rect.min.x + 18.0, rect.center().y);
    let dot = ThemeColor::from_lab(dot_col);
    painter.circle_filled(dot_pos, 7.5, to_color32(dot, 0.25));
    painter.circle_filled(dot_pos, 4.0, to_color32(dot, 1.0));
}

fn resolve_badge_text(badge: &TelemetryBadge, frame: &PaintFrame<'_>) -> String {
    badge.value_template.as_ref().map_or_else(
        || badge.value_text.clone(),
        |tpl| {
            let args: Vec<(&str, FluentValue<'_>)> = tpl
                .args
                .iter()
                .map(|(k, v)| (k.as_str(), FluentValue::from(v.as_str())))
                .collect();
            frame.localizer.format_with_args(tpl.key, &args)
        },
    )
}

/// Paints a compact passive [`TelemetryBadge`] (`32px` visual pill) with status dot, localized label, and tabular value pill.
pub fn paint_telemetry_badge(
    painter: &egui::Painter,
    rect: Rect,
    badge: &TelemetryBadge,
    frame: &PaintFrame<'_>,
) {
    let palette = &frame.styled.theme.palette;
    let badge_rect = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 32.0));
    paint_badge_shell(painter, badge_rect, badge.active, palette);
    let pill_text = resolve_badge_text(badge, frame);
    let chars = f32::from(u16::try_from(pill_text.chars().count().min(32)).unwrap_or(8));
    let pill_w = chars
        .mul_add(7.6, 18.0)
        .clamp(64.0, (badge_rect.width() * 0.62).max(64.0));
    let pill_rect = Rect::from_min_max(
        Pos2::new(
            badge_rect.max.x - pill_w - 6.0,
            badge_rect.center().y - 11.0,
        ),
        Pos2::new(badge_rect.max.x - 6.0, badge_rect.center().y + 11.0),
    );
    let (pill_fill, pill_ink) = if badge.active {
        (palette.primary_container, palette.on_primary_container)
    } else {
        (palette.tertiary_container, palette.on_tertiary_container)
    };
    painter.rect_filled(
        pill_rect,
        CornerRadius::same(11),
        to_color32(ThemeColor::from_lab(pill_fill), 1.0),
    );
    painter.with_clip_rect(pill_rect).text(
        pill_rect.center(),
        Align2::CENTER_CENTER,
        pill_text,
        FontId::monospace(12.0),
        to_color32(ThemeColor::from_lab(pill_ink), 1.0),
    );
    let label_rect = Rect::from_min_max(
        Pos2::new(badge_rect.min.x + 30.0, badge_rect.min.y),
        Pos2::new(pill_rect.min.x - 6.0, badge_rect.max.y),
    );
    painter.with_clip_rect(label_rect).text(
        Pos2::new(label_rect.min.x, badge_rect.center().y),
        Align2::LEFT_CENTER,
        frame.localizer.get(badge.label),
        FontId::proportional(13.0),
        to_color32(ThemeColor::from_lab(palette.on_surface), 1.0),
    );
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, Rect, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_theme::ResolvedTheme;

    use super::paint_badge_shell;

    #[test]
    fn paints_telemetry_badge_shell_headlessly() -> Result<(), vstrem_tokens::TokenError> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r = Rect::from_min_size(Pos2::ZERO, Vec2::new(252.0, 56.0));
            paint_badge_shell(ui.painter(), r, true, &theme.palette);
            paint_badge_shell(ui.painter(), r, false, &theme.palette);
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        Ok(())
    }
}
