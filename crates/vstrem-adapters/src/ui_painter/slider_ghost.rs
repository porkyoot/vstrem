//! Ghost-threshold comparator slider painter (`ComparatorButton`, live Cyan ghost bar, Magenta threshold).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_domain::ThresholdComparator;
use vstrem_ui_layout::IconGlyph;
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::checker_mask::capsule_half_height;
use super::events::PaintFrame;
use super::m3_shapes::build_concave_shape_mesh;
use super::slider_tracks::{
    BadgeStyle, CONTROL_GAP, CONTROL_HEIGHT, HEADER_BADGE_GAP, HEADER_HEIGHT, ROW_GAP, StepperBtn,
    TRACK_THICKNESS, badge_width_px, draw_badge, header, icon_button,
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
    let header_y = HEADER_HEIGHT.mul_add(0.5, rect.min.y);
    let live_str = format!(
        "{}%",
        vstrem_tokens::f32_to_u8_round(spec.live.clamp(0.0, 1.0) * 100.0)
    );
    let thr_str = format!(
        "{}%",
        vstrem_tokens::f32_to_u8_round(spec.threshold.clamp(0.0, 1.0) * 100.0)
    );
    let thr_w = badge_width_px(&thr_str);
    let live_w = badge_width_px(&live_str);
    let thr_cx = thr_w.mul_add(-0.5, rect.max.x);
    let live_cx = live_w.mul_add(-0.5, rect.max.x - thr_w - CONTROL_GAP);
    let label_max_x = (live_w.mul_add(-0.5, live_cx) - HEADER_BADGE_GAP).max(rect.min.x + 1.0);
    let label_rect =
        Rect::from_min_max(rect.min, Pos2::new(label_max_x, rect.min.y + HEADER_HEIGHT));
    header(painter, label_rect, spec.label, frame);
    draw_badge(
        painter,
        Pos2::new(thr_cx, header_y),
        &thr_str,
        BadgeStyle {
            bg: to_color32(ThemeColor::from_lab(p.tertiary_container), 1.0),
            border: to_color32(ThemeColor::from_lab(p.tertiary), 1.0),
            fg: to_color32(ThemeColor::from_lab(p.on_tertiary_container), 1.0),
        },
    );
    draw_badge(
        painter,
        Pos2::new(live_cx, header_y),
        &live_str,
        BadgeStyle {
            bg: to_color32(ThemeColor::from_lab(p.primary_container), 1.0),
            border: to_color32(ThemeColor::from_lab(p.primary), 1.0),
            fg: to_color32(ThemeColor::from_lab(p.on_primary_container), 1.0),
        },
    );
}

fn paint_capsule_clipped_fill(
    painter: &egui::Painter,
    capsule: Rect,
    fill_w: f32,
    fill: egui::Color32,
) {
    let w = capsule.width();
    let r = (capsule.height() * 0.5).min(w * 0.5);
    let clamped_w = fill_w.clamp(0.0, w);
    if clamped_w <= 0.5 {
        return;
    }
    let cy = capsule.center().y;
    let steps: u8 = 16;
    let mut top = Vec::with_capacity(usize::from(steps) + 1);
    let mut bot = Vec::with_capacity(usize::from(steps) + 1);
    for i in 0..=steps {
        let t = f32::from(i) / f32::from(steps);
        let dx = clamped_w * t;
        let hy = capsule_half_height(dx, w, r);
        let x = capsule.min.x + dx;
        top.push(Pos2::new(x, cy - hy));
        bot.push(Pos2::new(x, cy + hy));
    }
    top.extend(bot.into_iter().rev());
    painter.add(egui::Shape::mesh(build_concave_shape_mesh(&top, fill)));
}

fn ghost_track(painter: &egui::Painter, rect: Rect, spec: GhostSpec<'_>, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let y = CONTROL_HEIGHT.mul_add(0.5, rect.min.y + HEADER_HEIGHT + ROW_GAP);
    let track_min_x = CONTROL_GAP.mul_add(2.0, CONTROL_HEIGHT.mul_add(2.0, rect.min.x));
    let track_max_x = (rect.max.x - CONTROL_HEIGHT - CONTROL_GAP).max(track_min_x + 40.0);
    let r = Rect::from_min_max(
        Pos2::new(track_min_x, TRACK_THICKNESS.mul_add(-0.5, y)),
        Pos2::new(track_max_x, TRACK_THICKNESS.mul_add(0.5, y)),
    );
    painter.rect_filled(
        r,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.tertiary_container), 1.0),
    );
    let live_w = r.width() * spec.live.clamp(0.0, 1.0);
    paint_capsule_clipped_fill(
        painter,
        r,
        live_w,
        to_color32(ThemeColor::from_lab(p.primary), 0.35),
    );
    let x = r.width().mul_add(spec.threshold.clamp(0.0, 1.0), r.min.x);
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(x, y), Vec2::new(4.0, 36.0)),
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

struct ComparatorColors {
    fill: vstrem_tokens::LabColor,
    ink: vstrem_tokens::LabColor,
    stroke: Stroke,
}

fn paint_ghost_comparator(
    painter: &egui::Painter,
    left: Rect,
    spec: GhostSpec<'_>,
    p: &vstrem_tokens::ThemePalette,
) {
    let triggered = match spec.comparator {
        ThresholdComparator::GreaterOrEqual => spec.live >= spec.threshold,
        ThresholdComparator::LessOrEqual => spec.live <= spec.threshold,
    };
    let colors = if triggered {
        ComparatorColors {
            fill: p.secondary_container,
            ink: p.on_secondary_container,
            stroke: Stroke::new(2.0, to_color32(ThemeColor::from_lab(p.secondary), 1.0)),
        }
    } else {
        ComparatorColors {
            fill: p.surface_container,
            ink: p.on_surface,
            stroke: Stroke::NONE,
        }
    };
    painter.rect(
        left,
        CornerRadius::same(12),
        to_color32(ThemeColor::from_lab(colors.fill), 1.0),
        colors.stroke,
        StrokeKind::Inside,
    );
    painter.text(
        left.center(),
        Align2::CENTER_CENTER,
        comparator_symbol(spec.comparator),
        FontId::monospace(22.0),
        to_color32(ThemeColor::from_lab(colors.ink), 1.0),
    );
}

pub(super) fn paint_ghost(
    painter: &egui::Painter,
    rect: Rect,
    spec: GhostSpec<'_>,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    ghost_header(painter, rect, spec, frame);
    let rad = CONTROL_HEIGHT * 0.5;
    let y = CONTROL_HEIGHT.mul_add(0.5, rect.min.y + HEADER_HEIGHT + ROW_GAP);
    let left = Rect::from_center_size(Pos2::new(rect.min.x + rad, y), Vec2::splat(CONTROL_HEIGHT));
    paint_ghost_comparator(painter, left, spec, p);
    icon_button(
        painter,
        StepperBtn {
            center: Pos2::new(rect.min.x + CONTROL_HEIGHT + CONTROL_GAP + rad, y),
            radius: rad,
            icon: IconGlyph::Minus,
        },
        frame,
    );
    icon_button(
        painter,
        StepperBtn {
            center: Pos2::new(rect.max.x - rad, y),
            radius: rad,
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
