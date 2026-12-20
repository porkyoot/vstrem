//! Pure `accesskit::ActionRequest` -> [`UiInteractionEvent`] resolver over [`LayoutNode`].

use accesskit::{Action, ActionData, ActionRequest};
use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_domain::UnitFloat;
use vstrem_i18n::I18nKey;
use vstrem_tokens::{f32_to_u32_round_clamped, f64_to_f32};
use vstrem_ui_layout::{
    FloatingToolbar, LayoutNode, SegmentedGroupMolecule, SliderKind, SliderMolecule, WidgetId,
};

const A11Y_STEP: f32 = 0.05;

#[derive(Clone, Copy)]
struct A11yActionInput<'a> {
    action: Action,
    data: Option<&'a ActionData>,
}

/// Resolves an incoming AT [`ActionRequest`] against `root` into a [`UiInteractionEvent`].
#[must_use]
pub fn resolve_a11y_ui_event(
    root: &LayoutNode,
    request: &ActionRequest,
) -> Option<UiInteractionEvent> {
    let target = WidgetId(request.target_node.0);
    let input = A11yActionInput {
        action: request.action,
        data: request.data.as_ref(),
    };
    find_and_translate(root, target, input)
}

fn find_and_translate(
    node: &LayoutNode,
    target: WidgetId,
    input: A11yActionInput<'_>,
) -> Option<UiInteractionEvent> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => children
            .iter()
            .find_map(|c| find_and_translate(c, target, input)),
        LayoutNode::TonalInspectorCard(card) => card
            .children
            .iter()
            .find_map(|c| find_and_translate(c, target, input)),
        leaf => translate_matching_leaf(leaf, target, input),
    }
}

fn translate_matching_leaf(
    node: &LayoutNode,
    target: WidgetId,
    input: A11yActionInput<'_>,
) -> Option<UiInteractionEvent> {
    if let Some((id, key)) = clickable_leaf_key(node) {
        return (id == target && input.action == Action::Click)
            .then_some(UiInteractionEvent::Clicked(id, key));
    }
    match node {
        LayoutNode::SegmentedGroup(g) if g.id == target => {
            translate_segmented_action(g, input.action)
        }
        LayoutNode::FloatingToolbar(tb) if tb.id == target => {
            translate_toolbar_action(tb, input.action)
        }
        LayoutNode::Slider(s) if s.id == target => translate_slider_action(s, input),
        LayoutNode::OrbitalDirectionSphere(o) if o.id == target && !o.state.is_disabled() => {
            let cur = o
                .rotary_value
                .unwrap_or_else(|| UnitFloat::clamped(0.5))
                .get();
            step_or_set_value(o.id, o.label, cur, input)
        }
        _ => None,
    }
}

const fn clickable_leaf_key(node: &LayoutNode) -> Option<(WidgetId, I18nKey)> {
    match node {
        LayoutNode::DecoratorButton(b) if !b.state.is_disabled() => Some((b.id, b.label)),
        LayoutNode::IconButton(b) if !b.state.is_disabled() => Some((b.id, b.label)),
        LayoutNode::UnambiguousSwitch(s) if !s.state.is_disabled() => Some((s.id, s.label)),
        LayoutNode::ComparatorButton(c) if !c.state.is_disabled() => {
            Some((c.id, I18nKey::ComparatorGreaterEqual))
        }
        LayoutNode::RoundedMediaThumbnail(t) if !t.state.is_disabled() => Some((t.id, t.label)),
        LayoutNode::AnchoredBadge(b) if !b.state.is_disabled() => Some((b.id, b.label)),
        LayoutNode::MaterialChip(c) if !c.state.is_disabled() => Some((c.id, c.label)),
        LayoutNode::ExpressionDetectEditTile(t) => Some((t.id, t.label)),
        LayoutNode::StagingCommitBar(b) if !b.state.is_disabled() => {
            Some((b.id, I18nKey::StagingCommitToLive))
        }
        _ => None,
    }
}

fn translate_segmented_action(
    group: &SegmentedGroupMolecule,
    action: Action,
) -> Option<UiInteractionEvent> {
    if group.state.is_disabled() || group.items.is_empty() {
        return None;
    }
    let len = group.items.len();
    let idx = match action {
        Action::Click | Action::Increment => (group.selected_index + 1) % len,
        Action::Decrement => (group.selected_index + len - 1) % len,
        _ => return None,
    };
    Some(UiInteractionEvent::Clicked(
        group.id,
        group.items[idx].label,
    ))
}

fn translate_toolbar_action(
    toolbar: &FloatingToolbar,
    action: Action,
) -> Option<UiInteractionEvent> {
    if toolbar.items.is_empty() {
        return None;
    }
    let len = toolbar.items.len();
    let cur = toolbar.items.iter().position(|it| it.state.is_selected());
    let idx = match action {
        Action::Click | Action::Increment => cur.map_or(0, |i| (i + 1) % len),
        Action::Decrement => cur.map_or(len - 1, |i| (i + len - 1) % len),
        _ => return None,
    };
    Some(UiInteractionEvent::Clicked(
        toolbar.id,
        toolbar.items[idx].label,
    ))
}

fn translate_slider_action(
    slider: &SliderMolecule,
    input: A11yActionInput<'_>,
) -> Option<UiInteractionEvent> {
    if slider.state.is_disabled() {
        return None;
    }
    match &slider.kind {
        SliderKind::VrStepperHorizontal { value } | SliderKind::VrStepperVertical { value } => {
            step_or_set_value(slider.id, slider.label, value.get(), input)
        }
        SliderKind::GhostThresholdComparator { rule, .. } => {
            if input.action == Action::Click {
                Some(UiInteractionEvent::Clicked(
                    slider.id,
                    I18nKey::ComparatorGreaterEqual,
                ))
            } else {
                step_or_set_value(slider.id, slider.label, rule.threshold.get(), input)
            }
        }
        SliderKind::DiscreteNotchedIcon {
            selected_index,
            notches,
        } => translate_notched_slider(slider.id, *selected_index, notches.len(), input),
    }
}

fn step_or_set_value(
    id: WidgetId,
    label: I18nKey,
    current: f32,
    input: A11yActionInput<'_>,
) -> Option<UiInteractionEvent> {
    let next = match (input.action, input.data) {
        (Action::Increment, _) => (current + A11Y_STEP).clamp(0.0, 1.0),
        (Action::Decrement, _) => (current - A11Y_STEP).clamp(0.0, 1.0),
        (Action::SetValue, Some(ActionData::NumericValue(v))) => {
            let f = f64_to_f32(*v);
            f.is_finite().then(|| f.clamp(0.0, 1.0))?
        }
        _ => return None,
    };
    Some(UiInteractionEvent::SliderDragged(id, label, next))
}

fn translate_notched_slider(
    id: WidgetId,
    selected_index: usize,
    len: usize,
    input: A11yActionInput<'_>,
) -> Option<UiInteractionEvent> {
    if len == 0 {
        return None;
    }
    let max_idx = len - 1;
    let next_idx = match (input.action, input.data) {
        (Action::Click | Action::Increment, _) => (selected_index + 1).min(max_idx),
        (Action::Decrement, _) => selected_index.saturating_sub(1),
        (Action::SetValue, Some(ActionData::NumericValue(v))) => {
            let f = f64_to_f32(*v);
            if !f.is_finite() {
                return None;
            }
            let cap_u32 = u32::try_from(max_idx).unwrap_or(0);
            let scale = f32::from(u16::try_from(max_idx).unwrap_or(0));
            usize::try_from(f32_to_u32_round_clamped(f.clamp(0.0, 1.0) * scale, cap_u32))
                .unwrap_or(0)
        }
        _ => return None,
    };
    Some(UiInteractionEvent::NotchSelected(id, next_idx))
}

#[cfg(test)]
mod tests {
    use accesskit::{Action, ActionRequest, NodeId, TreeId};
    use vstrem_adapters::ui_painter::UiInteractionEvent;
    use vstrem_i18n::I18nKey;
    use vstrem_ui_layout::{IconButton, IconGlyph, InteractionState, LayoutNode, WidgetId};

    use super::resolve_a11y_ui_event;

    #[test]
    fn ignores_disabled_buttons_and_clicks_enabled_buttons() {
        let mk = |state| {
            LayoutNode::IconButton(IconButton {
                id: WidgetId(42),
                label: I18nKey::ShellThemeToggle,
                icon: IconGlyph::ThemeMode,
                state,
            })
        };
        let req = ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: NodeId(42),
            data: None,
        };
        assert!(resolve_a11y_ui_event(&mk(InteractionState::Disabled), &req).is_none());
        assert_eq!(
            resolve_a11y_ui_event(&mk(InteractionState::Resting), &req),
            Some(UiInteractionEvent::Clicked(
                WidgetId(42),
                I18nKey::ShellThemeToggle
            ))
        );
    }
}
