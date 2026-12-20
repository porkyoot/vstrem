//! Box, focus halo, and ghost-threshold wave rendering helpers for `ui_painter`.

use egui::{Pos2, Rect};
use vstrem_ui_layout::{LayoutNode, SliderKind, WidgetId};
use vstrem_ui_theme::{ResolvedWidgetStyle, StyledTree, ThemeColor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CornerRadii {
    pub nw: u8,
    pub ne: u8,
    pub se: u8,
    pub sw: u8,
}

impl CornerRadii {
    #[must_use]
    pub const fn egui(self) -> egui::CornerRadius {
        egui::CornerRadius {
            nw: self.nw,
            ne: self.ne,
            se: self.se,
            sw: self.sw,
        }
    }
}

#[derive(Clone, Copy)]
struct GhostWave {
    pub live: f32,
    pub threshold: f32,
}

pub fn to_color32(color: ThemeColor, opacity: f32) -> egui::Color32 {
    let a = vstrem_tokens::f32_to_u8_round(opacity.clamp(0.0, 1.0) * 255.0);
    let [r, g, b, alpha] = color.to_srgba8(a);
    egui::Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

fn find_ghost_bar(node: &LayoutNode, target: WidgetId) -> Option<GhostWave> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_ghost_bar(c, target))
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_ghost_bar(c, target))
        }
        LayoutNode::Slider(s) if s.id == target => match &s.kind {
            SliderKind::GhostThresholdComparator { live_value, rule } => Some(GhostWave {
                live: live_value.get(),
                threshold: rule.threshold.get(),
            }),
            _ => None,
        },
        _ => None,
    }
}

pub struct GhostDrawCtx<'a> {
    pub node: &'a LayoutNode,
    pub target: WidgetId,
    pub styled: &'a StyledTree,
}

pub fn maybe_draw_ghost_wave(painter: &egui::Painter, rect: Rect, ctx: &GhostDrawCtx<'_>) {
    let Some(wave) = find_ghost_bar(ctx.node, ctx.target) else {
        return;
    };
    let styled = ctx.styled;
    let cyan = to_color32(ThemeColor::from_lab(styled.theme.palette.primary), 0.35);
    let magenta = to_color32(ThemeColor::from_lab(styled.theme.palette.tertiary), 1.0);
    let fill_w = (rect.width() * wave.live.clamp(0.0, 1.0)).max(2.0);
    let ghost_rect = Rect::from_min_size(rect.min, egui::Vec2::new(fill_w, rect.height()));
    painter.rect_filled(ghost_rect, egui::CornerRadius::same(14), cyan);
    let marker_x = rect
        .width()
        .mul_add(wave.threshold.clamp(0.0, 1.0), rect.min.x);
    let marker_rect = Rect::from_min_max(
        Pos2::new(marker_x - 3.0, rect.min.y + 4.0),
        Pos2::new(marker_x + 3.0, rect.max.y - 4.0),
    );
    painter.rect_filled(marker_rect, egui::CornerRadius::same(3), magenta);
}

pub fn draw_styled_box(
    painter: &egui::Painter,
    rect: Rect,
    style: &ResolvedWidgetStyle,
    label: &str,
) {
    let rounding = egui::CornerRadius::same(vstrem_tokens::f32_to_u8_round(style.corner_radius_px));
    let fill = to_color32(style.background, style.opacity);
    let stroke = style.border.map_or(egui::Stroke::NONE, |b| {
        egui::Stroke::new(1.0, to_color32(b, style.opacity))
    });
    painter.rect(rect, rounding, fill, stroke, egui::StrokeKind::Inside);
    if let Some(halo) = style.focus_halo {
        let halo_r = egui::CornerRadius::same(rounding.nw.saturating_add(3));
        painter.rect_stroke(
            rect.expand(halo.width_px + 1.0),
            halo_r,
            egui::Stroke::new(halo.width_px, to_color32(halo.color, 1.0)),
            egui::StrokeKind::Outside,
        );
    }
    let font_id = if (style.font_axis.mono - 1.0).abs() < 0.1 {
        egui::FontId::monospace(14.0)
    } else {
        egui::FontId::proportional(15.0)
    };
    painter.with_clip_rect(rect).text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_id,
        to_color32(style.foreground, style.opacity),
    );
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{LabColor, f32_to_u8_round};

    use super::to_color32;
    use vstrem_ui_theme::ThemeColor;

    #[test]
    fn converts_lab_and_clamps_u8_cleanly() -> Result<(), vstrem_tokens::TokenError> {
        assert_eq!(f32_to_u8_round(-5.0), 0);
        assert_eq!(f32_to_u8_round(300.0), 255);
        let c = to_color32(ThemeColor::from_lab(LabColor::new(50.0, 0.0, 0.0)?), 0.5);
        assert_eq!(c.a(), 128);
        Ok(())
    }
}
