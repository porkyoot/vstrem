//! Shared parsimonious builders for Batch B (`Face` & `Ambiance`) pages.

use vstrem_domain::{GhostThreshold, UnitFloat};
use vstrem_i18n::I18nKey;

use super::pages_widgets::{filter_chip, inspector_row};
use crate::molecules::{SegmentedGroupMolecule, SegmentedItem, SliderKind, SliderMolecule};
use crate::roles::{IconGlyph, InteractionState, SegmentedGroupKind, WidgetId};
use crate::tree::LayoutNode;

/// Builds a `SegmentedItem` leaf specification.
#[must_use]
pub const fn seg_item(id: u64, label: I18nKey, icon: IconGlyph) -> SegmentedItem {
    SegmentedItem {
        id: WidgetId(id),
        label,
        icon,
    }
}

/// Builds a 3-segment (or N-segment) `ExclusiveConnected` sub-navigation bar.
#[must_use]
pub fn subnav_group(
    id: u64,
    items: &[SegmentedItem],
    selected_index: usize,
    state: InteractionState,
) -> LayoutNode {
    LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
        id: WidgetId(id),
        role_label: I18nKey::SegmentedGroupRole,
        kind: SegmentedGroupKind::ExclusiveConnected,
        items: items.to_vec(),
        selected_index,
        state,
    })
}

/// Builds a resting `ExclusiveConnected` segmented group wrapping `selected_segment` modulo item count.
#[must_use]
pub fn exclusive_group(id: u64, items: &[SegmentedItem], selected_segment: usize) -> LayoutNode {
    let idx = selected_segment % items.len().max(1);
    subnav_group(id, items, idx, InteractionState::Resting)
}

/// Builds a wrapped 4-chip selector row with the first chip active.
#[must_use]
pub fn chip_row_4(row_id: u64, first_icon: IconGlyph, specs: [(u64, I18nKey); 4]) -> LayoutNode {
    let chips = specs
        .into_iter()
        .enumerate()
        .map(|(idx, (id, key))| filter_chip(id, key, (idx == 0).then_some(first_icon), idx == 0))
        .collect();
    inspector_row(row_id, 8.0, chips)
}

/// Builds a `GhostThresholdComparator` slider molecule.
#[must_use]
pub const fn ghost_slider(
    id: u64,
    label: I18nKey,
    live_value: UnitFloat,
    rule: GhostThreshold,
) -> LayoutNode {
    LayoutNode::Slider(SliderMolecule {
        id: WidgetId(id),
        label,
        kind: SliderKind::GhostThresholdComparator { live_value, rule },
        state: InteractionState::Resting,
        scroll_wheel_first: true,
    })
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{GhostThreshold, ThresholdComparator, UnitFloat};
    use vstrem_i18n::I18nKey;

    use super::{chip_row_4, exclusive_group, ghost_slider, seg_item};
    use crate::roles::IconGlyph;
    use crate::tree::LayoutNode;

    #[test]
    fn batch_b_helpers_build_expected_molecules() {
        let g = exclusive_group(
            1,
            &[
                seg_item(2, I18nKey::NavFace, IconGlyph::Face),
                seg_item(3, I18nKey::NavAmbiance, IconGlyph::Ambiance),
            ],
            4,
        );
        assert!(matches!(g, LayoutNode::SegmentedGroup(m) if m.selected_index == 0));
        let row = chip_row_4(
            4,
            IconGlyph::Face,
            [
                (5, I18nKey::NavLive),
                (6, I18nKey::NavAvatar),
                (7, I18nKey::NavFace),
                (8, I18nKey::NavAmbiance),
            ],
        );
        assert!(matches!(
            &row,
            LayoutNode::Box { children, .. }
                if children.len() == 4
                    && matches!(
                        &children[0],
                        LayoutNode::MaterialChip(c) if c.selected && c.icon == Some(IconGlyph::Face)
                    )
                    && matches!(
                        &children[1],
                        LayoutNode::MaterialChip(c) if !c.selected && c.icon.is_none()
                    )
        ));
        let sl = ghost_slider(
            9,
            I18nKey::SliderValueRole,
            UnitFloat::clamped(0.5),
            GhostThreshold {
                comparator: ThresholdComparator::GreaterOrEqual,
                threshold: UnitFloat::clamped(0.5),
                disable_blink_while_active: false,
            },
        );
        assert!(matches!(sl, LayoutNode::Slider(_)));
    }
}
