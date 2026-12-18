//! Composed slider molecule rendering; labels and values remain outside every track.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_domain::ThresholdComparator;
use vstrem_ui_layout::{IconGlyph, LayoutNode, SliderKind, SliderMolecule, WidgetId};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;

const CONTROL_HEIGHT: f32 = 56.0;
const TRACK_THICKNESS: f32 = 28.0;
const HEADER_HEIGHT: f32 = 28.0;
const NOTCH_HEIGHT: f32 = 116.0;

fn slider_node(root: &LayoutNode, id: WidgetId) -> Option<&SliderMolecule> {
    match root {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|child| slider_node(child, id))
        }
        LayoutNode::TonalInspectorCard(card) => card
            .children
            .iter()
            .find_map(|child| slider_node(child, id)),
        LayoutNode::Slider(slider) if slider.id == id => Some(slider),
        _ => None,
    }
}

fn text(painter: &egui::Painter, pos: Pos2, value: &str, font: FontId, color: egui::Color32) {
    painter.text(pos, Align2::LEFT_CENTER, value, font, color);
}

fn header(painter: &egui::Painter, rect: Rect, label: &str, value: &str, frame: &PaintFrame<'_>) {
    let palette = &frame.styled.theme.palette;
    text(
        painter,
        Pos2::new(rect.min.x, rect.min.y + 12.0),
        label,
        FontId::proportional(15.0),
        to_color32(ThemeColor::from_lab(palette.on_surface), 1.0),
    );
    if !value.is_empty() {
        let badge = Rect::from_center_size(
            Pos2::new(rect.max.x - 28.0, rect.min.y + 12.0),
            Vec2::new(56.0, 24.0),
        );
        painter.rect_filled(
            badge,
            CornerRadius::same(12),
            to_color32(ThemeColor::from_lab(palette.surface_container_high), 1.0),
        );
        painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            value,
            FontId::monospace(12.0),
            to_color32(ThemeColor::from_lab(palette.on_surface), 1.0),
        );
    }
}

fn icon_button(painter: &egui::Painter, center: Pos2, icon: IconGlyph, frame: &PaintFrame<'_>) {
    let palette = &frame.styled.theme.palette;
    let rect = Rect::from_center_size(center, Vec2::splat(CONTROL_HEIGHT));
    painter.circle_filled(
        center,
        CONTROL_HEIGHT * 0.5,
        to_color32(ThemeColor::from_lab(palette.surface_container), 1.0),
    );
    draw_vector_icon(
        painter,
        center,
        icon,
        to_color32(ThemeColor::from_lab(palette.on_surface), 1.0),
    );
    let _ = rect;
}

fn track(painter: &egui::Painter, rect: Rect, value: f32, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let pos = rect.width().mul_add(value.clamp(0.0, 1.0), rect.min.x);
    let base = to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0);
    let cyan = to_color32(ThemeColor::from_lab(p.primary), 1.0);
    painter.rect_filled(rect, CornerRadius::same(14), base);
    painter.rect_filled(
        Rect::from_min_max(rect.min, Pos2::new(pos, rect.max.y)),
        CornerRadius::same(14),
        cyan,
    );
    painter.circle_filled(Pos2::new(pos, rect.center().y), 12.0, cyan);
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(pos, rect.center().y), Vec2::new(4.0, 40.0)),
        CornerRadius::same(2),
        cyan,
    );
}

fn horizontal(
    painter: &egui::Painter,
    rect: Rect,
    value: f32,
    label: &str,
    frame: &PaintFrame<'_>,
) {
    let ratio = vstrem_tokens::f32_to_u8_round(value * 100.0);
    header(painter, rect, label, &format!("{ratio}%"), frame);
    let y = rect.min.y + HEADER_HEIGHT + CONTROL_HEIGHT * 0.5;
    icon_button(
        painter,
        Pos2::new(rect.min.x + 28.0, y),
        IconGlyph::Minus,
        frame,
    );
    icon_button(
        painter,
        Pos2::new(rect.max.x - 28.0, y),
        IconGlyph::Plus,
        frame,
    );
    let track_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, y),
        Vec2::new((rect.width() - 128.0).max(40.0), TRACK_THICKNESS),
    );
    track(painter, track_rect, value, frame);
}

fn vertical(painter: &egui::Painter, rect: Rect, value: f32, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let x = rect.center().x;
    icon_button(
        painter,
        Pos2::new(x, rect.min.y + 28.0),
        IconGlyph::Plus,
        frame,
    );
    let track_rect = Rect::from_center_size(
        Pos2::new(x, rect.min.y + 28.0 + 56.0 + 80.0),
        Vec2::new(TRACK_THICKNESS, 160.0),
    );
    let y = track_rect.max.y - track_rect.height() * value.clamp(0.0, 1.0);
    painter.rect_filled(
        track_rect,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
    );
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(track_rect.min.x, y), track_rect.max),
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.primary), 1.0),
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(x, y), Vec2::new(40.0, 6.0)),
        CornerRadius::same(3),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
    icon_button(
        painter,
        Pos2::new(x, track_rect.max.y + 28.0),
        IconGlyph::Minus,
        frame,
    );
    painter.text(
        Pos2::new(x, rect.max.y - 12.0),
        Align2::CENTER_CENTER,
        format!("{}%", vstrem_tokens::f32_to_u8_round(value * 100.0)),
        FontId::monospace(12.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

fn notched(
    painter: &egui::Painter,
    rect: Rect,
    selected: usize,
    count: usize,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let x0 = rect.min.x + 12.0;
    let width = (rect.width() - 24.0).max(1.0);
    let y = rect.min.y + HEADER_HEIGHT + 24.0;
    let rail = Rect::from_center_size(
        Pos2::new(rect.center().x, y),
        Vec2::new(width, TRACK_THICKNESS),
    );
    painter.rect_filled(
        rail,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
    );
    for index in 0..count {
        let t = if count > 1 {
            index as f32 / (count - 1) as f32
        } else {
            0.5
        };
        let x = width.mul_add(t, x0);
        painter.circle_filled(
            Pos2::new(x, y),
            if index == selected { 7.0 } else { 3.0 },
            to_color32(ThemeColor::from_lab(p.primary), 1.0),
        );
    }
}

fn ghost(
    painter: &egui::Painter,
    rect: Rect,
    live: f32,
    threshold: f32,
    comparator: ThresholdComparator,
    label: &str,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    header(
        painter,
        rect,
        label,
        &format!("{:.0}% / {:.0}%", live * 100.0, threshold * 100.0),
        frame,
    );
    let y = rect.min.y + HEADER_HEIGHT + CONTROL_HEIGHT * 0.5;
    let left = Rect::from_center_size(Pos2::new(rect.min.x + 28.0, y), Vec2::splat(CONTROL_HEIGHT));
    painter.rect_filled(
        left,
        CornerRadius::same(12),
        to_color32(ThemeColor::from_lab(p.surface_container), 1.0),
    );
    painter.text(
        left.center(),
        Align2::CENTER_CENTER,
        match comparator {
            ThresholdComparator::GreaterOrEqual => "≥",
            ThresholdComparator::LessOrEqual => "≤",
        },
        FontId::monospace(22.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
    icon_button(
        painter,
        Pos2::new(rect.min.x + 88.0, y),
        IconGlyph::Minus,
        frame,
    );
    icon_button(
        painter,
        Pos2::new(rect.max.x - 28.0, y),
        IconGlyph::Plus,
        frame,
    );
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
        Rect::from_min_max(r.min, Pos2::new(r.width().mul_add(live, r.min.x), r.max.y)),
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.primary), 0.35),
    );
    let x = r.width().mul_add(threshold, r.min.x);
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

/// Paints a composed slider molecule in the resolved control bounds.
pub fn paint_slider(
    painter: &egui::Painter,
    rect: Rect,
    id: WidgetId,
    frame: &PaintFrame<'_>,
) -> bool {
    let Some(slider) = slider_node(frame.root, id) else {
        return false;
    };
    match &slider.kind {
        SliderKind::VrStepperHorizontal { value } => horizontal(
            painter,
            rect,
            value.get(),
            frame.localizer.get(slider.label),
            frame,
        ),
        SliderKind::VrStepperVertical { value } => vertical(painter, rect, value.get(), frame),
        SliderKind::DiscreteNotchedIcon {
            selected_index,
            notches,
        } => {
            notched(painter, rect, *selected_index, notches.len(), frame);
            header(painter, rect, frame.localizer.get(slider.label), "", frame);
            for (index, notch) in notches.iter().enumerate() {
                let x = (rect.width() - 24.0).mul_add(
                    if notches.len() > 1 {
                        index as f32 / (notches.len() - 1) as f32
                    } else {
                        0.5
                    },
                    rect.min.x + 12.0,
                );
                draw_vector_icon(
                    painter,
                    Pos2::new(x, rect.min.y + HEADER_HEIGHT + 36.0),
                    notch.icon,
                    to_color32(
                        ThemeColor::from_lab(frame.styled.theme.palette.on_surface_variant),
                        1.0,
                    ),
                );
                painter.text(
                    Pos2::new(x, rect.max.y - 12.0),
                    Align2::CENTER_CENTER,
                    frame.localizer.get(notch.caption),
                    FontId::proportional(11.0),
                    to_color32(
                        ThemeColor::from_lab(frame.styled.theme.palette.on_surface),
                        1.0,
                    ),
                );
            }
        }
        SliderKind::GhostThresholdComparator { live_value, rule } => {
            ghost(
                painter,
                rect,
                live_value.get(),
                rule.threshold.get(),
                rule.comparator,
                frame.localizer.get(slider.label),
                frame,
            );
        }
    }
    true
}
