//! Widget-specific pointer drag, stepper click, and TUI filter/search interaction helpers.

use egui::{Pos2, Rect, Response, Ui};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::{
    KittyCompatibleTuiLogTerminal, LayoutNode, SliderKind, SliderMolecule, WidgetId,
};

use super::events::{UiInteractionEvent, find_layout_node};
use super::orbital_sphere_painter::orbital_rotary_hit_value;
use super::tui_toolbar_painter::interact_tui_filter_chips;

const STEPPER_DELTA: f32 = 0.05;

pub(super) fn find_widget_node(root: &LayoutNode, target: WidgetId) -> Option<&LayoutNode> {
    find_layout_node(root, &|node| match node {
        LayoutNode::Slider(s) if s.id == target => Some(node),
        LayoutNode::OrbitalDirectionSphere(o) if o.id == target => Some(node),
        LayoutNode::SpringSpeedCurveEditor(s) if s.id == target => Some(node),
        LayoutNode::KittyCompatibleTuiLogTerminal(t) if t.id == target => Some(node),
        _ => None,
    })
}

fn slider_horizontal_event(
    slider: &SliderMolecule,
    rect: Rect,
    pos: Pos2,
    clicked: bool,
) -> UiInteractionEvent {
    if clicked && pos.x <= rect.min.x + 56.0 {
        return UiInteractionEvent::Scrolled(slider.id, slider.label, -STEPPER_DELTA);
    }
    if clicked && pos.x >= rect.max.x - 56.0 {
        return UiInteractionEvent::Scrolled(slider.id, slider.label, STEPPER_DELTA);
    }
    let track_min = rect.min.x + 64.0;
    let track_max = (rect.max.x - 64.0).max(track_min + 40.0);
    let norm = ((pos.x - track_min) / (track_max - track_min)).clamp(0.0, 1.0);
    UiInteractionEvent::SliderDragged(slider.id, slider.label, norm)
}

fn slider_vertical_event(
    slider: &SliderMolecule,
    rect: Rect,
    pos: Pos2,
    clicked: bool,
) -> UiInteractionEvent {
    let btn_r: f32 = if rect.height() < 240.0 { 20.0 } else { 28.0 };
    let plus_bottom = btn_r.mul_add(2.0, rect.min.y);
    let minus_top = btn_r.mul_add(-2.0, rect.max.y - 28.0);
    if clicked && pos.y <= plus_bottom {
        return UiInteractionEvent::Scrolled(slider.id, slider.label, STEPPER_DELTA);
    }
    if clicked && pos.y >= minus_top {
        return UiInteractionEvent::Scrolled(slider.id, slider.label, -STEPPER_DELTA);
    }
    let track_top = plus_bottom + 6.0;
    let track_bot = (minus_top - 6.0).max(track_top + 36.0);
    let norm = ((track_bot - pos.y) / (track_bot - track_top)).clamp(0.0, 1.0);
    UiInteractionEvent::SliderDragged(slider.id, slider.label, norm)
}

fn slider_ghost_event(
    slider: &SliderMolecule,
    rect: Rect,
    pos: Pos2,
    clicked: bool,
) -> UiInteractionEvent {
    if clicked && pos.x <= rect.min.x + 56.0 {
        return UiInteractionEvent::Clicked(slider.id, I18nKey::ComparatorGreaterEqual);
    }
    if clicked && pos.x >= rect.min.x + 60.0 && pos.x <= rect.min.x + 120.0 {
        return UiInteractionEvent::Scrolled(slider.id, slider.label, -STEPPER_DELTA);
    }
    if clicked && pos.x >= rect.max.x - 56.0 {
        return UiInteractionEvent::Scrolled(slider.id, slider.label, STEPPER_DELTA);
    }
    let track_min = rect.min.x + 128.0;
    let track_max = (rect.max.x - 64.0).max(track_min + 40.0);
    let norm = ((pos.x - track_min) / (track_max - track_min)).clamp(0.0, 1.0);
    UiInteractionEvent::SliderDragged(slider.id, slider.label, norm)
}

fn interact_slider(
    slider: &SliderMolecule,
    rect: Rect,
    resp: &Response,
) -> Option<UiInteractionEvent> {
    let clicked = resp.clicked();
    if !(clicked || resp.dragged()) {
        return None;
    }
    let pos = resp.interact_pointer_pos()?;
    match &slider.kind {
        SliderKind::VrStepperHorizontal { .. } => {
            Some(slider_horizontal_event(slider, rect, pos, clicked))
        }
        SliderKind::VrStepperVertical { .. } => {
            Some(slider_vertical_event(slider, rect, pos, clicked))
        }
        SliderKind::GhostThresholdComparator { .. } => {
            Some(slider_ghost_event(slider, rect, pos, clicked))
        }
        SliderKind::DiscreteNotchedIcon { notches, .. } if !notches.is_empty() => {
            let rel =
                ((pos.x - (rect.min.x + 18.0)) / (rect.width() - 36.0).max(1.0)).clamp(0.0, 1.0);
            let max_i = notches.len().saturating_sub(1);
            let max_f = f32::from(u16::try_from(max_i).unwrap_or(1));
            let idx = vstrem_tokens::f32_to_usize_round_clamped(rel * max_f, max_i);
            Some(UiInteractionEvent::NotchSelected(slider.id, idx))
        }
        SliderKind::DiscreteNotchedIcon { .. } => None,
    }
}

fn interact_tui_search_keys(
    ui: &Ui,
    term: &KittyCompatibleTuiLogTerminal,
) -> Option<UiInteractionEvent> {
    let mut next = term.search_query.clone();
    let mut changed = false;
    ui.input(|inp| {
        for ev in &inp.events {
            match ev {
                egui::Event::Text(txt) => {
                    next.push_str(txt);
                    changed = true;
                }
                egui::Event::Key {
                    key: egui::Key::Backspace,
                    pressed: true,
                    ..
                } if next.pop().is_some() => {
                    changed = true;
                }
                _ => {}
            }
        }
    });
    changed.then_some(UiInteractionEvent::TuiSearchChanged(term.id, next))
}

pub(super) fn interact_specialized_widget(
    ui: &Ui,
    node: &LayoutNode,
    rect: Rect,
    resp: &Response,
) -> Option<UiInteractionEvent> {
    match node {
        LayoutNode::Slider(slider) => interact_slider(slider, rect, resp),
        LayoutNode::OrbitalDirectionSphere(o) if resp.dragged() || resp.clicked() => {
            if o.rotary_value.is_some()
                && let Some(pos) = resp.interact_pointer_pos()
                && let Some(norm) = orbital_rotary_hit_value(rect, pos)
            {
                return Some(UiInteractionEvent::SliderDragged(o.id, o.label, norm));
            }
            if resp.dragged() {
                let d = resp.drag_delta();
                return Some(UiInteractionEvent::OrbitalDragged(
                    o.id,
                    d.x * 0.015,
                    -d.y * 0.015,
                ));
            }
            None
        }
        LayoutNode::SpringSpeedCurveEditor(s) if resp.dragged() || resp.clicked() => {
            let pos = resp.interact_pointer_pos()?;
            let plot = rect.shrink2(egui::Vec2::new(18.0, 22.0));
            let nx = ((pos.x - plot.min.x) / plot.width().max(1.0)).clamp(0.0, 1.0);
            let ny = ((pos.y - plot.min.y) / plot.height().max(1.0)).clamp(0.0, 1.0);
            Some(UiInteractionEvent::SpringDragged(
                s.id,
                (1.0 - nx).mul_add(740.0, 60.0),
                ny.mul_add(1.6, 0.2),
            ))
        }
        LayoutNode::KittyCompatibleTuiLogTerminal(term) => {
            if resp.clicked()
                && let Some(pos) = resp.interact_pointer_pos()
                && let Some(ev) = interact_tui_filter_chips(term, rect, pos)
            {
                return Some(ev);
            }
            resp.hovered()
                .then(|| interact_tui_search_keys(ui, term))
                .flatten()
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Vec2};
    use vstrem_domain::UnitFloat;
    use vstrem_i18n::I18nKey;
    use vstrem_ui_layout::{SliderKind, SliderMolecule, WidgetId};

    use super::{slider_ghost_event, slider_horizontal_event, slider_vertical_event};
    use crate::ui_painter::events::UiInteractionEvent;

    #[test]
    fn slider_hit_zones_emit_steppers_comparator_and_drag_values() {
        let h_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(360.0, 86.0));
        let sl = SliderMolecule::new(
            WidgetId(2001),
            I18nKey::SliderValueRole,
            SliderKind::VrStepperHorizontal {
                value: UnitFloat::clamped(0.5),
            },
        );
        assert!(matches!(
            slider_horizontal_event(&sl, h_rect, Pos2::new(20.0, 50.0), true),
            UiInteractionEvent::Scrolled(WidgetId(2001), _, d) if d < 0.0
        ));
        assert!(matches!(
            slider_horizontal_event(&sl, h_rect, Pos2::new(340.0, 50.0), true),
            UiInteractionEvent::Scrolled(WidgetId(2001), _, d) if d > 0.0
        ));
        assert!(matches!(
            slider_horizontal_event(&sl, h_rect, Pos2::new(180.0, 50.0), false),
            UiInteractionEvent::SliderDragged(WidgetId(2001), _, v) if (v - 0.5).abs() < 0.05
        ));
        let v_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(76.0, 260.0));
        assert!(matches!(
            slider_vertical_event(&sl, v_rect, Pos2::new(38.0, 20.0), true),
            UiInteractionEvent::Scrolled(_, _, d) if d > 0.0
        ));
        assert!(matches!(
            slider_ghost_event(&sl, h_rect, Pos2::new(20.0, 50.0), true),
            UiInteractionEvent::Clicked(_, I18nKey::ComparatorGreaterEqual)
        ));
    }
}
