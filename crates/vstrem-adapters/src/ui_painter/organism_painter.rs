//! Material Design 3 Expressive organism dispatcher (`StudioNavRail`, `FloatingToolbar`, `LivePiP`).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_i18n::{FluentValue, I18nKey};
use vstrem_ui_layout::{FloatingToolbar, LayoutNode, LivePiPMonitorFrame, WidgetId};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::nav_rail_painter::paint_nav_rail;
use super::stage_viewport_painter::paint_stage_viewport_slot;
use super::tui_terminal_painter::paint_kitty_tui_terminal;

fn paint_floating_toolbar(
    painter: &egui::Painter,
    rect: Rect,
    tb: &FloatingToolbar,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    painter.rect(
        rect,
        CornerRadius::same(32),
        to_color32(ThemeColor::from_lab(p.surface_container_highest), 1.0),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
        ),
        StrokeKind::Inside,
    );
    let count = tb.items.len().max(1);
    for (idx, item) in tb.items.iter().enumerate() {
        let frac = (f32::from(u16::try_from(idx).unwrap_or(0)) + 0.5)
            / f32::from(u16::try_from(count).unwrap_or(1));
        let center = if tb.horizontal {
            Pos2::new(rect.width().mul_add(frac, rect.min.x), rect.center().y)
        } else {
            Pos2::new(rect.center().x, rect.height().mul_add(frac, rect.min.y))
        };
        let bg = to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0);
        painter.circle_filled(center, 22.0, bg);
        let fg = to_color32(ThemeColor::from_lab(p.on_surface), 1.0);
        draw_vector_icon(painter, center, item.icon, fg);
    }
}

fn paint_pip_crosshair(painter: &egui::Painter, rect: Rect, grid: Stroke) {
    let cx = rect.center().x;
    let cy = rect.center().y;
    painter.line_segment(
        [
            Pos2::new(cx, rect.min.y + 12.0),
            Pos2::new(cx, rect.max.y - 12.0),
        ],
        grid,
    );
    painter.line_segment(
        [
            Pos2::new(rect.min.x + 12.0, cy),
            Pos2::new(rect.max.x - 12.0, cy),
        ],
        grid,
    );
}

fn paint_live_pip(
    painter: &egui::Painter,
    rect: Rect,
    pip: &LivePiPMonitorFrame,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let bg = to_color32(ThemeColor::from_lab(p.surface_container_lowest), 1.0);
    let border = Stroke::new(
        1.5,
        to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
    );
    painter.rect(rect, CornerRadius::same(20), bg, border, StrokeKind::Inside);
    if let Some(tex_id) = frame.viewport_textures.live_pip {
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(tex_id, rect.shrink(2.0), uv, egui::Color32::WHITE);
    }
    let grid = Stroke::new(
        1.0,
        to_color32(ThemeColor::from_lab(p.outline_variant), 0.35),
    );
    paint_pip_crosshair(painter, rect, grid);
    let badge = Rect::from_min_size(
        Pos2::new(rect.min.x + 12.0, rect.min.y + 12.0),
        Vec2::new(98.0, 24.0),
    );
    let (pill_fill, pill_ink) = if pip.active {
        (p.secondary_container, p.on_secondary_container)
    } else {
        (p.error, p.on_error)
    };
    painter.rect_filled(
        badge,
        CornerRadius::same(12),
        to_color32(ThemeColor::from_lab(pill_fill), 1.0),
    );
    let pip_text = frame.localizer.format_with_args(
        I18nKey::PipLiveFpsBadge,
        &[("fps", FluentValue::from(pip.fps))],
    );
    painter.text(
        badge.center(),
        Align2::CENTER_CENTER,
        pip_text,
        FontId::monospace(10.5),
        to_color32(ThemeColor::from_lab(pill_ink), 1.0),
    );
}

fn find_organism(root: &LayoutNode, target: WidgetId) -> Option<&LayoutNode> {
    match root {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_organism(c, target))
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_organism(c, target))
        }
        LayoutNode::StudioNavRail(r) if r.id == target => Some(root),
        LayoutNode::FloatingToolbar(t) if t.id == target => Some(root),
        LayoutNode::LivePiPMonitorFrame(p) if p.id == target => Some(root),
        LayoutNode::StageViewportSlot(s) if s.id == target => Some(root),
        LayoutNode::KittyCompatibleTuiLogTerminal(t) if t.id == target => Some(root),
        _ => None,
    }
}

/// Attempts to paint a composited M3 Expressive organism (`StudioNavRail`, `FloatingToolbar`, `LivePiP`).
pub fn try_paint_organism(
    painter: &egui::Painter,
    rect: Rect,
    target: WidgetId,
    frame: &PaintFrame<'_>,
) -> bool {
    let Some(node) = find_organism(frame.root, target) else {
        return false;
    };
    match node {
        LayoutNode::StudioNavRail(rail) => paint_nav_rail(painter, rect, rail, frame),
        LayoutNode::FloatingToolbar(tb) => paint_floating_toolbar(painter, rect, tb, frame),
        LayoutNode::LivePiPMonitorFrame(pip) => paint_live_pip(painter, rect, pip, frame),
        LayoutNode::StageViewportSlot(slot) => {
            paint_stage_viewport_slot(painter, rect, slot, frame);
        }
        LayoutNode::KittyCompatibleTuiLogTerminal(term) => {
            paint_kitty_tui_terminal(painter, rect, term, frame);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use vstrem_domain::PipAnchorCorner;
    use vstrem_ui_layout::{LayoutNode, LivePiPMonitorFrame, WidgetId};

    use super::find_organism;

    #[test]
    fn locates_live_pip_organism() {
        let pip = LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
            id: WidgetId(3),
            anchor: PipAnchorCorner::TopRight,
            fps: 120,
            active: true,
        });
        assert!(find_organism(&pip, WidgetId(3)).is_some());
        assert!(find_organism(&pip, WidgetId(4)).is_none());
    }
}
