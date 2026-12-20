//! Material Design 3 Expressive organism dispatcher (`StudioNavRail`, `FloatingToolbar`, `LivePiP`).

use egui::{CornerRadius, Pos2, Rect, Stroke};
use vstrem_ui_layout::{FloatingToolbar, IconGlyph, LayoutNode, WidgetId};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::{sdf_callback::SdfPaintCallback, sdf_shaders::SdfShaderKind};

#[derive(Clone, Copy)]
struct ToolbarItemSpec {
    id: WidgetId,
    center: Pos2,
    icon: IconGlyph,
    use_sphere: bool,
}

fn paint_toolbar_item(painter: &egui::Painter, spec: ToolbarItemSpec, frame: &PaintFrame<'_>) {
    if spec.use_sphere {
        let sphere_rect = Rect::from_center_size(spec.center, egui::Vec2::splat(48.0));
        painter.add(
            SdfPaintCallback::for_widget(SdfShaderKind::OrbitalDirectionSphere, spec.id)
                .into_paint_callback(sphere_rect),
        );
        return;
    }
    let p = &frame.styled.theme.palette;
    let btn_bg = to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0);
    painter.circle(
        spec.center,
        24.0,
        btn_bg,
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 0.55),
        ),
    );
    draw_vector_icon(
        painter,
        spec.center,
        spec.icon,
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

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
        egui::StrokeKind::Inside,
    );
    let count = tb.items.len().max(1);
    let is_camera_vertical = !tb.horizontal && count >= 3;
    for (idx, item) in tb.items.iter().enumerate() {
        let frac = (f32::from(u16::try_from(idx).unwrap_or(0)) + 0.5)
            / f32::from(u16::try_from(count).unwrap_or(1));
        let center = if tb.horizontal {
            Pos2::new(rect.width().mul_add(frac, rect.min.x), rect.center().y)
        } else {
            Pos2::new(rect.center().x, rect.height().mul_add(frac, rect.min.y))
        };
        let spec = ToolbarItemSpec {
            id: item.id,
            center,
            icon: item.icon,
            use_sphere: is_camera_vertical && idx == 1,
        };
        paint_toolbar_item(painter, spec, frame);
    }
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

/// Draws a `1px` `#586e75` vertical hairline separating orbital spheres from the CIELAB picker inside a 2-segment floating pod.
pub fn paint_pod_segment_divider(
    painter: &egui::Painter,
    rect: Rect,
    origin: Pos2,
    frame: &PaintFrame<'_>,
) {
    let mut sphere_max_x = f32::NEG_INFINITY;
    let mut picker_min_x = f32::INFINITY;
    for c in &frame.solved.controls {
        let cr = Rect::from_min_size(
            Pos2::new(origin.x + c.x, origin.y + c.y),
            egui::Vec2::new(c.width, c.height),
        );
        if !rect.contains(cr.center()) {
            continue;
        }
        if super::cielab_geom::find_picker_colors(frame.root, c.id).is_some() {
            picker_min_x = picker_min_x.min(cr.min.x);
        } else if c.label == vstrem_i18n::I18nKey::OrbitalSphereRole
            || c.label == vstrem_i18n::I18nKey::OrbitalElevationLabel
        {
            sphere_max_x = sphere_max_x.max(cr.max.x);
        }
    }
    if sphere_max_x.is_finite() && picker_min_x.is_finite() && picker_min_x > sphere_max_x {
        let x = f32::midpoint(sphere_max_x, picker_min_x);
        let palette = &frame.styled.theme.palette;
        let outline = to_color32(ThemeColor::from_lab(palette.outline_variant), 1.0);
        painter.line_segment(
            [
                Pos2::new(x, rect.min.y + 14.0),
                Pos2::new(x, rect.max.y - 14.0),
            ],
            Stroke::new(1.0, outline),
        );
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
        LayoutNode::StudioNavRail(rail) => {
            super::nav_rail_painter::paint_nav_rail(painter, rect, rail, frame);
        }
        LayoutNode::FloatingToolbar(tb) => paint_floating_toolbar(painter, rect, tb, frame),
        LayoutNode::LivePiPMonitorFrame(pip) => {
            super::live_pip_painter::paint_live_pip(painter, rect, pip, frame);
        }
        LayoutNode::StageViewportSlot(slot) => {
            super::stage_viewport_painter::paint_stage_viewport_slot(painter, rect, slot, frame);
        }
        LayoutNode::KittyCompatibleTuiLogTerminal(term) => {
            super::tui_terminal_painter::paint_kitty_tui_terminal(painter, rect, term, frame);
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
