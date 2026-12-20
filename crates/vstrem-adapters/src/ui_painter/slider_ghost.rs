//! Ghost-threshold comparator slider painter (`ComparatorButton`, live Cyan ghost bar, Magenta threshold).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_domain::ThresholdComparator;
use vstrem_ui_layout::IconGlyph;
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::slider_tracks::{
    BadgeStyle, CONTROL_HEIGHT, HEADER_HEIGHT, StepperBtn, TRACK_THICKNESS, draw_badge, header,
    icon_button,
};

#[derive(Clone, Copy)]
pub(super) struct GhostSpec<'a> {
    pub live: f32,
    pub threshold: f32,
    pub comparator: ThresholdComparator,
    pub label: &'a str,
}

fn ghost_header(painter: &egui::Painter, rect: Rect, spec: GhostSpec<'_>, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    header(painter, rect, spec.label, frame);
    let live_str = format!(
        "{}%",
        vstrem_tokens::f32_to_u8_round(spec.live.clamp(0.0, 1.0) * 100.0)
    );
    let thr_str = format!(
        "{}%",
        vstrem_tokens::f32_to_u8_round(spec.threshold.clamp(0.0, 1.0) * 100.0)
    );
    draw_badge(
        painter,
        Pos2::new(rect.max.x - 26.0, rect.min.y + 12.0),
        &thr_str,
        BadgeStyle {
            bg: to_color32(ThemeColor::from_lab(p.tertiary_container), 1.0),
            border: to_color32(ThemeColor::from_lab(p.tertiary), 1.0),
            fg: to_color32(ThemeColor::from_lab(p.on_tertiary_container), 1.0),
        },
    );
    draw_badge(
        painter,
        Pos2::new(rect.max.x - 82.0, rect.min.y + 12.0),
        &live_str,
        BadgeStyle {
            bg: to_color32(ThemeColor::from_lab(p.primary_container), 1.0),
            border: to_color32(ThemeColor::from_lab(p.primary), 1.0),
            fg: to_color32(ThemeColor::from_lab(p.on_primary_container), 1.0),
        },
    );
}

fn ghost_track(painter: &egui::Painter, rect: Rect, spec: GhostSpec<'_>, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let y = CONTROL_HEIGHT.mul_add(0.5, rect.min.y + HEADER_HEIGHT);
    let r = Rect::from_center_size(
        Pos2::new(rect.center().x + 16.0, y),
        Vec2::new((rect.width() - 176.0).max(40.0), TRACK_THICKNESS),
    );
    painter.rect_filled(
        r,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.tertiary_container), 1.0),
    );
    painter.rect_filled(
        Rect::from_min_max(
            r.min,
            Pos2::new(r.width().mul_add(spec.live, r.min.x), r.max.y),
        ),
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.primary), 0.35),
    );
    let x = r.width().mul_add(spec.threshold, r.min.x);
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(x, y), Vec2::new(4.0, 40.0)),
        CornerRadius::same(2),
        to_color32(ThemeColor::from_lab(p.tertiary), 1.0),
    );
    painter.rect_stroke(
        r,
        CornerRadius::same(14),
        Stroke::new(1.0, to_color32(ThemeColor::from_lab(p.tertiary), 1.0)),
        StrokeKind::Inside,
    );
}

const fn comparator_symbol(comparator: ThresholdComparator) -> &'static str {
    match comparator {
        ThresholdComparator::GreaterOrEqual => "≥",
        ThresholdComparator::LessOrEqual => "≤",
    }
}

pub(super) fn paint_ghost(
    painter: &egui::Painter,
    rect: Rect,
    spec: GhostSpec<'_>,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    ghost_header(painter, rect, spec, frame);
    let y = CONTROL_HEIGHT.mul_add(0.5, rect.min.y + HEADER_HEIGHT);
    let left = Rect::from_center_size(Pos2::new(rect.min.x + 28.0, y), Vec2::splat(CONTROL_HEIGHT));
    painter.rect_filled(
        left,
        CornerRadius::same(12),
        to_color32(ThemeColor::from_lab(p.surface_container), 1.0),
    );
    painter.text(
        left.center(),
        Align2::CENTER_CENTER,
        comparator_symbol(spec.comparator),
        FontId::monospace(22.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
    let r = CONTROL_HEIGHT * 0.5;
    icon_button(
        painter,
        StepperBtn {
            center: Pos2::new(rect.min.x + 88.0, y),
            radius: r,
            icon: IconGlyph::Minus,
        },
        frame,
    );
    icon_button(
        painter,
        StepperBtn {
            center: Pos2::new(rect.max.x - 28.0, y),
            radius: r,
            icon: IconGlyph::Plus,
        },
        frame,
    );
    ghost_track(painter, rect, spec, frame);
}

#[cfg(test)]
mod tests {
    use vstrem_domain::ThresholdComparator;

    use super::comparator_symbol;

    #[test]
    fn comparator_symbols_match_threshold_semantics() {
        assert_eq!(comparator_symbol(ThresholdComparator::GreaterOrEqual), "≥");
        assert_eq!(comparator_symbol(ThresholdComparator::LessOrEqual), "≤");
    }
}
