//! Vertical `VrStepperVertical` slider track painter (`+` top, `28px` cutout track, `-` bottom, badge).

use egui::{CornerRadius, Pos2, Rect, Vec2};
use vstrem_ui_layout::IconGlyph;
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::slider_tracks::{BadgeStyle, StepperBtn, TRACK_THICKNESS, draw_badge, icon_button};

struct VerticalBounds {
    plus_y: f32,
    minus_y: f32,
    track: Rect,
}

fn vertical_track_bounds(rect: Rect, btn_r: f32) -> VerticalBounds {
    let x = rect.center().x;
    let plus_y = rect.min.y + btn_r;
    let badge_y = rect.max.y - 12.0;
    let minus_y = badge_y - 16.0 - btn_r;
    let track_top = plus_y + btn_r + 6.0;
    let track_bot = (minus_y - btn_r - 6.0).max(track_top + 36.0);
    let track = Rect::from_min_max(
        Pos2::new(TRACK_THICKNESS.mul_add(-0.5, x), track_top),
        Pos2::new(TRACK_THICKNESS.mul_add(0.5, x), track_bot),
    );
    VerticalBounds {
        plus_y,
        minus_y,
        track,
    }
}

fn paint_vertical_track(
    painter: &egui::Painter,
    track_rect: Rect,
    value: f32,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let x = track_rect.center().x;
    let y = track_rect
        .height()
        .mul_add(-value.clamp(0.0, 1.0), track_rect.max.y);
    let inactive_max_y = (y - 6.0).max(track_rect.min.y);
    let active_min_y = (y + 6.0).min(track_rect.max.y);
    let cyan = to_color32(ThemeColor::from_lab(p.primary), 1.0);
    if inactive_max_y > track_rect.min.y + 2.0 {
        painter.rect_filled(
            Rect::from_min_max(track_rect.min, Pos2::new(track_rect.max.x, inactive_max_y)),
            CornerRadius {
                nw: 14,
                ne: 14,
                sw: 4,
                se: 4,
            },
            to_color32(ThemeColor::from_lab(p.primary_container), 1.0),
        );
    }
    if track_rect.max.y > active_min_y + 2.0 {
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(track_rect.min.x, active_min_y), track_rect.max),
            CornerRadius {
                nw: 4,
                ne: 4,
                sw: 14,
                se: 14,
            },
            cyan,
        );
    }
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(x, y), Vec2::new(36.0, 4.0)),
        CornerRadius::same(2),
        cyan,
    );
}

pub(super) fn vertical(painter: &egui::Painter, rect: Rect, value: f32, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let x = rect.center().x;
    let btn_r = if rect.height() < 240.0 { 20.0 } else { 28.0 };
    let bounds = vertical_track_bounds(rect, btn_r);
    icon_button(
        painter,
        StepperBtn {
            center: Pos2::new(x, bounds.plus_y),
            radius: btn_r,
            icon: IconGlyph::Plus,
        },
        frame,
    );
    paint_vertical_track(painter, bounds.track, value, frame);
    icon_button(
        painter,
        StepperBtn {
            center: Pos2::new(x, bounds.minus_y),
            radius: btn_r,
            icon: IconGlyph::Minus,
        },
        frame,
    );
    let val_str = format!("{}%", vstrem_tokens::f32_to_u8_round(value * 100.0));
    draw_badge(
        painter,
        Pos2::new(x, rect.max.y - 12.0),
        &val_str,
        BadgeStyle {
            bg: to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
            border: to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
            fg: to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
        },
    );
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Vec2};

    use super::vertical_track_bounds;

    #[test]
    fn vertical_track_sits_strictly_between_plus_and_minus_buttons() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(76.0, 260.0));
        let bounds = vertical_track_bounds(rect, 28.0);
        assert!(bounds.track.min.y > bounds.plus_y + 28.0);
        assert!(bounds.track.max.y < bounds.minus_y - 28.0);
    }
}
