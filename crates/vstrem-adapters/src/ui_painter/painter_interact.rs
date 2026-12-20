//! Pointer hover, press, click, drag, and scroll-wheel interaction routing for `ui_painter`.

use egui::{Rect, Ui};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout as layout;

use super::events::{PaintFrame, UiInteractionEvent};
use super::painter_interact_widgets::{find_widget_node, interact_specialized_widget};

fn resolve_segmented_click(
    node: &layout::LayoutNode,
    target: layout::WidgetId,
    rect: Rect,
    pos: egui::Pos2,
) -> Option<(layout::WidgetId, I18nKey)> {
    match node {
        layout::LayoutNode::Container { children, .. }
        | layout::LayoutNode::Box { children, .. } => children
            .iter()
            .find_map(|c| resolve_segmented_click(c, target, rect, pos)),
        layout::LayoutNode::TonalInspectorCard(card) => card
            .children
            .iter()
            .find_map(|c| resolve_segmented_click(c, target, rect, pos)),
        layout::LayoutNode::SegmentedGroup(g) if g.id == target && !g.items.is_empty() => {
            let rel = ((pos.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 0.999);
            let len_f = f32::from(u16::try_from(g.items.len()).unwrap_or(1));
            let idx = (0..g.items.len())
                .find(|&i| rel < f32::from(u16::try_from(i + 1).unwrap_or(1)) / len_f)
                .unwrap_or(0);
            let item = g.items[idx];
            Some((item.id, item.label))
        }
        layout::LayoutNode::FloatingToolbar(tb) if tb.id == target && !tb.items.is_empty() => {
            let rel = if tb.horizontal {
                ((pos.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 0.999)
            } else {
                ((pos.y - rect.min.y) / rect.height().max(1.0)).clamp(0.0, 0.999)
            };
            let len_f = f32::from(u16::try_from(tb.items.len()).unwrap_or(1));
            let idx = (0..tb.items.len())
                .find(|&i| rel < f32::from(u16::try_from(i + 1).unwrap_or(1)) / len_f)
                .unwrap_or(0);
            let item = tb.items[idx];
            Some((item.id, item.label))
        }
        _ => None,
    }
}

fn resolve_rail_click(rect: Rect, pos: egui::Pos2) -> I18nKey {
    if pos.y < rect.min.y + 56.0 {
        return I18nKey::ShellVirtualCamera;
    }
    if pos.y < rect.min.y + 104.0 {
        return I18nKey::ShellInspectorCollapse;
    }
    if pos.y > rect.max.y - 44.0 {
        return I18nKey::ShellThemeToggle;
    }
    let rel = ((pos.y - (rect.min.y + 104.0)) / (rect.height() - 148.0).max(1.0)).clamp(0.0, 0.999);
    let dests = [
        I18nKey::NavLive,
        I18nKey::NavAvatar,
        I18nKey::NavFace,
        I18nKey::NavAmbiance,
        I18nKey::NavPropsFx,
        I18nKey::NavSystem,
    ];
    let idx = (0..dests.len())
        .find(|&i| rel < f32::from(u16::try_from(i + 1).unwrap_or(1)) / 6.0)
        .unwrap_or(0);
    dests[idx]
}

fn resolve_click_target(
    rect: Rect,
    ctrl: &layout::ControlBounds,
    pos: Option<egui::Pos2>,
    root: &layout::LayoutNode,
) -> UiInteractionEvent {
    let Some(p) = pos else {
        return UiInteractionEvent::Clicked(ctrl.id, ctrl.label);
    };
    if ctrl.label == I18nKey::StagingCommitToLive {
        let key = if p.x < rect.center().x {
            I18nKey::StagingDiscardDraft
        } else {
            I18nKey::StagingCommitToLive
        };
        return UiInteractionEvent::Clicked(ctrl.id, key);
    }
    if ctrl.id == layout::WidgetId(5001) || ctrl.id == layout::WidgetId(3001) {
        return UiInteractionEvent::Clicked(ctrl.id, resolve_rail_click(rect, p));
    }
    if let Some((seg_id, seg_key)) = resolve_segmented_click(root, ctrl.id, rect, p) {
        return UiInteractionEvent::Clicked(seg_id, seg_key);
    }
    UiInteractionEvent::Clicked(ctrl.id, ctrl.label)
}

/// Captures hover, press, click, drag, and scroll-wheel events on a solved control.
pub fn interact_standard_control(
    ui: &Ui,
    rect: Rect,
    ctrl: &layout::ControlBounds,
    frame: &PaintFrame<'_>,
) -> Vec<UiInteractionEvent> {
    let mut out = Vec::new();
    let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
    let resp = ui.interact(
        rect,
        ui.make_persistent_id(egui::IdSalt::new(ctrl.id.0)),
        egui::Sense::click_and_drag(),
    );
    if resp.hovered() {
        out.push(UiInteractionEvent::Hovered(ctrl.id));
    }
    if resp.is_pointer_button_down_on() {
        out.push(UiInteractionEvent::PointerDown(ctrl.id));
    } else if resp.drag_stopped() || resp.clicked() {
        out.push(UiInteractionEvent::PointerUp(ctrl.id));
    }
    if let Some(node) = find_widget_node(frame.root, ctrl.id)
        && let Some(ev) = interact_specialized_widget(ui, node, rect, &resp)
    {
        out.push(ev);
        return out;
    }
    if resp.clicked() {
        out.push(resolve_click_target(
            rect,
            ctrl,
            resp.interact_pointer_pos(),
            frame.root,
        ));
    }
    if resp.hovered() && scroll_y.abs() > 0.1 {
        out.push(UiInteractionEvent::Scrolled(
            ctrl.id,
            ctrl.label,
            scroll_y * 0.002,
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Vec2};
    use vstrem_i18n::I18nKey;

    use super::resolve_rail_click;

    #[test]
    fn rail_click_maps_top_middle_and_bottom_zones() {
        let rail = Rect::from_min_size(Pos2::ZERO, Vec2::new(88.0, 600.0));
        assert_eq!(
            resolve_rail_click(rail, Pos2::new(44.0, 20.0)),
            I18nKey::ShellVirtualCamera
        );
        assert_eq!(
            resolve_rail_click(rail, Pos2::new(44.0, 80.0)),
            I18nKey::ShellInspectorCollapse
        );
        assert_eq!(
            resolve_rail_click(rail, Pos2::new(44.0, 580.0)),
            I18nKey::ShellThemeToggle
        );
        assert_eq!(
            resolve_rail_click(rail, Pos2::new(44.0, 120.0)),
            I18nKey::NavLive
        );
    }
}
