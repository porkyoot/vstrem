//! Pure projection of [`StorybookPlaygroundState`] onto a declarative [`LayoutNode`] tree.

use vstrem_domain::UnitFloat;

use super::playground_state::{InteractionMode, StorybookPlaygroundState};
use crate::atoms::M3BadgeKind;
use crate::molecules::SliderKind;
use crate::roles::{InteractionState, WidgetId};
use crate::tree::LayoutNode;

fn live_state(
    state: &StorybookPlaygroundState,
    id: WidgetId,
    base: InteractionState,
) -> InteractionState {
    if base.is_disabled() {
        return InteractionState::Disabled;
    }
    if state.pressed == Some(id) {
        return InteractionState::Pressed;
    }
    if state.hovered == Some(id) {
        return InteractionState::VrFocused;
    }
    base
}

fn project_control_atom(node: LayoutNode, state: &StorybookPlaygroundState) -> LayoutNode {
    match node {
        LayoutNode::DecoratorButton(mut b) => {
            b.state = live_state(state, b.id, b.state);
            LayoutNode::DecoratorButton(b)
        }
        LayoutNode::IconButton(mut b) => {
            b.state = live_state(state, b.id, b.state);
            LayoutNode::IconButton(b)
        }
        LayoutNode::UnambiguousSwitch(mut s) => {
            s.checked = state.switch_states.get(&s.id).copied().unwrap_or(s.checked);
            s.state = live_state(state, s.id, s.state);
            LayoutNode::UnambiguousSwitch(s)
        }
        LayoutNode::ComparatorButton(mut c) => {
            c.comparator = state.fixture.threshold_rule.comparator;
            let base = if state.fixture.live_detected {
                InteractionState::Selected
            } else {
                c.state
            };
            c.state = live_state(state, c.id, base);
            LayoutNode::ComparatorButton(c)
        }
        other => project_media_atom(other, state),
    }
}

fn project_media_atom(node: LayoutNode, state: &StorybookPlaygroundState) -> LayoutNode {
    match node {
        LayoutNode::MaterialChip(mut c) => {
            c.selected = state
                .chip_selected
                .get(&c.id)
                .copied()
                .unwrap_or(c.selected);
            c.state = live_state(state, c.id, c.state);
            LayoutNode::MaterialChip(c)
        }
        LayoutNode::AnchoredBadge(mut b) => {
            b.selected = state
                .chip_selected
                .get(&b.id)
                .copied()
                .unwrap_or(b.selected);
            if b.id.0 == 1312 {
                b.badge = (state.badge_count > 0)
                    .then(|| M3BadgeKind::LargeCount(state.badge_count.to_string()));
            }
            b.state = live_state(state, b.id, b.state);
            LayoutNode::AnchoredBadge(b)
        }
        LayoutNode::RoundedMediaThumbnail(mut t) => {
            let sel = state.chip_selected.get(&t.id).copied().unwrap_or(false);
            let base = if sel {
                InteractionState::VrFocused
            } else {
                InteractionState::Resting
            };
            t.state = live_state(state, t.id, base);
            LayoutNode::RoundedMediaThumbnail(t)
        }
        other => other,
    }
}

fn project_expression_tile(
    mut tile: crate::molecules::ExpressionDetectEditTile,
    state: &StorybookPlaygroundState,
) -> LayoutNode {
    tile.is_edit_target = tile.id == state.edit_target_tile;
    if tile.id.0 == 2202 || tile.id.0 == 2204 {
        tile.live_detected = state.fixture.live_detected;
        tile.live_intensity = if tile.live_detected {
            state.fixture.live_wave_value
        } else {
            UnitFloat::ZERO
        };
    }
    LayoutNode::ExpressionDetectEditTile(tile)
}

fn project_molecule_or_organism(node: LayoutNode, state: &StorybookPlaygroundState) -> LayoutNode {
    match node {
        LayoutNode::Slider(mut s) => {
            if let SliderKind::VrStepperHorizontal { value } = &mut s.kind
                && let Some(&override_val) = state.slider_values.get(&s.id)
            {
                *value = override_val;
            }
            s.state = live_state(state, s.id, s.state);
            LayoutNode::Slider(s)
        }
        LayoutNode::ExpressionDetectEditTile(tile) => project_expression_tile(tile, state),
        LayoutNode::OrbitalDirectionSphere(mut o) => {
            if o.id.0 == 3113 {
                o.direction = state.secondary_orbital;
            }
            o.state = live_state(state, o.id, o.state);
            LayoutNode::OrbitalDirectionSphere(o)
        }
        LayoutNode::KittyCompatibleTuiLogTerminal(mut t) => {
            t.filter_level = state.tui_filter;
            t.search_query.clone_from(&state.tui_search);
            t.state = live_state(state, t.id, t.state);
            LayoutNode::KittyCompatibleTuiLogTerminal(t)
        }
        other => project_control_atom(other, state),
    }
}

/// Projects live interactive [`StorybookPlaygroundState`] onto `root` when in `LiveInteractive` mode.
#[must_use]
pub fn project_playground_layout(root: LayoutNode, state: &StorybookPlaygroundState) -> LayoutNode {
    if matches!(state.mode, InteractionMode::ForcedState(_)) {
        return root;
    }
    match root {
        LayoutNode::Container {
            id,
            direction,
            surface,
            children,
        } => LayoutNode::Container {
            id,
            direction,
            surface,
            children: children
                .into_iter()
                .map(|c| project_playground_layout(c, state))
                .collect(),
        },
        LayoutNode::Box {
            id,
            direction,
            surface,
            layout,
            children,
        } => LayoutNode::Box {
            id,
            direction,
            surface,
            layout,
            children: children
                .into_iter()
                .map(|c| project_playground_layout(c, state))
                .collect(),
        },
        LayoutNode::TonalInspectorCard(mut card) => {
            card.children = card
                .children
                .into_iter()
                .map(|c| project_playground_layout(c, state))
                .collect();
            LayoutNode::TonalInspectorCard(card)
        }
        leaf => project_molecule_or_organism(leaf, state),
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::project_playground_layout;
    use crate::roles::{InteractionState, WidgetId};
    use crate::storybook::catalog::StoryRegistry;
    use crate::storybook::fixtures::StoryPreset;
    use crate::storybook::playground_reduce::reduce_storybook;
    use crate::storybook::playground_state::{
        InteractionMode, PlaygroundEvent, StorybookPlaygroundState,
    };

    #[test]
    fn projects_live_state_and_skips_when_forced() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut s = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);
        s = reduce_storybook(&s, PlaygroundEvent::HoverChanged(Some(WidgetId(1201))), 0.0);
        let controls = StoryRegistry::find("atoms/icon-switch-comparator").ok_or("missing")?;
        let built = controls.build(&s.fixture, None);
        assert_ne!(project_playground_layout(built.clone(), &s), built);
        s.mode = InteractionMode::ForcedState(InteractionState::Disabled);
        assert_eq!(project_playground_layout(built.clone(), &s), built);
        Ok(())
    }
}
