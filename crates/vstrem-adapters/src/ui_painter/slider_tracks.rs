//! Shared header, badge, stepper button, and horizontal track painters for `SliderMolecule`.

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_layout::IconGlyph;
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;

pub(super) const CONTROL_HEIGHT: f32 = 56.0;
pub(super) const TRACK_THICKNESS: f32 = 28.0;
pub(super) const HEADER_HEIGHT: f32 = 20.0;

#[derive(Clone, Copy)]
pub(super) struct BadgeStyle {
    pub bg: Color32,
    pub border: Color32,
    pub fg: Color32,
}

fn badge_width_px(text_val: &str) -> f32 {
    f32::mul_add(
        f32::from(u16::try_from(text_val.chars().count()).unwrap_or(4)),
        7.5,
        16.0,
    )
    .max(48.0)
}

pub(super) fn draw_badge(painter: &egui::Painter, center: Pos2, text_val: &str, style: BadgeStyle) {
    let w = badge_width_px(text_val);
    let badge = Rect::from_center_size(center, Vec2::new(w, 22.0));
    painter.rect(
        badge,
        CornerRadius::same(11),
        style.bg,
        Stroke::new(1.0, style.border),
        StrokeKind::Inside,
    );
    painter.text(
        badge.center(),
        Align2::CENTER_CENTER,
        text_val,
        FontId::monospace(11.5),
        style.fg,
    );
}

pub(super) fn header(painter: &egui::Painter, rect: Rect, label: &str, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    painter.text(
        Pos2::new(rect.min.x, rect.min.y + 12.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(15.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

#[derive(Clone, Copy)]
struct HeaderValueSpec<'a> {
    label: &'a str,
    value: &'a str,
}

fn header_with_value(
    painter: &egui::Painter,
    rect: Rect,
    spec: HeaderValueSpec<'_>,
    frame: &PaintFrame<'_>,
) {
    header(painter, rect, spec.label, frame);
    if !spec.value.is_empty() {
        let p = &frame.styled.theme.palette;
        draw_badge(
            painter,
            Pos2::new(rect.max.x - 28.0, rect.min.y + 12.0),
            spec.value,
            BadgeStyle {
                bg: to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
                border: to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
                fg: to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
            },
        );
    }
}

#[derive(Clone, Copy)]
pub(super) struct StepperBtn {
    pub center: Pos2,
    pub radius: f32,
    pub icon: IconGlyph,
}

pub(super) fn icon_button(painter: &egui::Painter, btn: StepperBtn, frame: &PaintFrame<'_>) {
    let palette = &frame.styled.theme.palette;
    painter.circle_filled(
        btn.center,
        btn.radius,
        to_color32(ThemeColor::from_lab(palette.surface_container), 1.0),
    );
    draw_vector_icon(
        painter,
        btn.center,
        btn.icon,
        to_color32(ThemeColor::from_lab(palette.on_surface), 1.0),
    );
}

fn horizontal_track(painter: &egui::Painter, rect: Rect, value: f32, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let pos = rect.width().mul_add(value.clamp(0.0, 1.0), rect.min.x);
    let active_max_x = (pos - 6.0).max(rect.min.x);
    let inactive_min_x = (pos + 6.0).min(rect.max.x);
    let cyan = to_color32(ThemeColor::from_lab(p.primary), 1.0);
    if active_max_x > rect.min.x + 2.0 {
        painter.rect_filled(
            Rect::from_min_max(rect.min, Pos2::new(active_max_x, rect.max.y)),
            CornerRadius {
                nw: 14,
                sw: 14,
                ne: 4,
                se: 4,
            },
            cyan,
        );
    }
    if rect.max.x > inactive_min_x + 2.0 {
        let inactive = Rect::from_min_max(Pos2::new(inactive_min_x, rect.min.y), rect.max);
        painter.rect_filled(
            inactive,
            CornerRadius {
                nw: 4,
                sw: 4,
                ne: 14,
                se: 14,
            },
            to_color32(ThemeColor::from_lab(p.primary_container), 1.0),
        );
        painter.circle_filled(
            Pos2::new(inactive.max.x - 8.0, inactive.center().y),
            2.0,
            cyan,
        );
    }
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(pos, rect.center().y), Vec2::new(4.0, 36.0)),
        CornerRadius::same(2),
        cyan,
    );
}

#[derive(Clone, Copy)]
pub(super) struct HorizontalSpec<'a> {
    pub label: &'a str,
    pub value: f32,
}

pub(super) fn horizontal(
    painter: &egui::Painter,
    rect: Rect,
    spec: HorizontalSpec<'_>,
    frame: &PaintFrame<'_>,
) {
    let pct = format!("{}%", vstrem_tokens::f32_to_u8_round(spec.value * 100.0));
    header_with_value(
        painter,
        rect,
        HeaderValueSpec {
            label: spec.label,
            value: &pct,
        },
        frame,
    );
    let y = CONTROL_HEIGHT.mul_add(0.5, rect.min.y + HEADER_HEIGHT);
    let r = CONTROL_HEIGHT * 0.5;
    icon_button(
        painter,
        StepperBtn {
            center: Pos2::new(rect.min.x + 28.0, y),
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
    let track_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, y),
        Vec2::new((rect.width() - 128.0).max(40.0), TRACK_THICKNESS),
    );
    horizontal_track(painter, track_rect, spec.value, frame);
}

#[cfg(test)]
mod tests {
    use super::badge_width_px;

    #[test]
    fn badge_width_enforces_floor_and_grows_for_long_values() {
        assert!((badge_width_px("0%") - 48.0).abs() < 1e-3);
        assert!(badge_width_px("100% / 95%") > badge_width_px("62%"));
    }
}
