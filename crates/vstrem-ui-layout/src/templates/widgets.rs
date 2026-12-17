//! Shared semantic widget builders for `templates/` and `pages/`.

use vstrem_domain::{GhostThreshold, UnitFloat};
use vstrem_i18n::I18nKey;

use crate::atoms::{DecoratorButton, M3ChipKind, MaterialChip, TelemetryBadge, UnambiguousSwitch};
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::molecules::{SegmentedGroupMolecule, SegmentedItem, SliderKind, SliderMolecule};
use crate::roles::{
    DecoratorButtonVariant, IconGlyph, InteractionState, SegmentedGroupKind, SurfaceRole, WidgetId,
};
use crate::tree::{LayoutNode, StackDirection};

/// Builds a `SegmentedItem` leaf specification.
#[must_use]
pub const fn seg_item(id: u64, label: I18nKey, icon: IconGlyph) -> SegmentedItem {
    SegmentedItem {
        id: WidgetId(id),
        label,
        icon,
    }
}

/// Parameterized `SegmentedGroupMolecule` builder.
#[must_use]
pub const fn seg_group(
    id: u64,
    kind: SegmentedGroupKind,
    items: Vec<SegmentedItem>,
    selected_index: usize,
) -> LayoutNode {
    LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
        id: WidgetId(id),
        role_label: I18nKey::SegmentedGroupRole,
        kind,
        items,
        selected_index,
        state: InteractionState::Resting,
    })
}

/// Builds an N-segment `ExclusiveConnected` sub-navigation bar.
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

/// Builds a horizontal `VrStepperHorizontal` slider molecule.
#[must_use]
pub const fn slider_h(
    id: u64,
    label: I18nKey,
    value: UnitFloat,
    state: InteractionState,
) -> LayoutNode {
    LayoutNode::Slider(SliderMolecule {
        id: WidgetId(id),
        label,
        kind: SliderKind::VrStepperHorizontal { value },
        state,
        scroll_wheel_first: true,
    })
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

/// Specification for building a [`DecoratorButton`] atom.
#[derive(Clone, Copy)]
pub struct BtnSpec {
    /// Stable widget identifier.
    pub id: u64,
    /// Localized label key.
    pub label: I18nKey,
    /// Leading icon glyph.
    pub icon: IconGlyph,
    /// Visual variant.
    pub variant: DecoratorButtonVariant,
}

/// Builds a `DecoratorButton` atom.
#[must_use]
pub const fn dec_btn(spec: BtnSpec, state: InteractionState) -> LayoutNode {
    LayoutNode::DecoratorButton(DecoratorButton {
        id: WidgetId(spec.id),
        label: spec.label,
        icon: spec.icon,
        variant: spec.variant,
        state,
    })
}

/// Builds an `UnambiguousSwitch` atom.
#[must_use]
pub const fn switch_atom(
    id: u64,
    label: I18nKey,
    checked: bool,
    state: InteractionState,
) -> LayoutNode {
    LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
        id: WidgetId(id),
        label,
        checked,
        state,
    })
}

/// Builds a `MaterialChip` filter atom.
#[must_use]
pub const fn filter_chip(
    id: u64,
    label: I18nKey,
    icon: Option<IconGlyph>,
    selected: bool,
) -> LayoutNode {
    LayoutNode::MaterialChip(MaterialChip {
        id: WidgetId(id),
        label,
        icon,
        kind: M3ChipKind::Filter,
        selected,
        state: InteractionState::Resting,
    })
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

/// Builds a `TelemetryBadge` atom.
#[must_use]
pub const fn badge(id: u64, label: I18nKey, value_text: String, active: bool) -> LayoutNode {
    LayoutNode::TelemetryBadge(TelemetryBadge {
        id: WidgetId(id),
        label,
        value_text,
        value_template: None,
        active,
    })
}

/// Wraps `children` in a wrapped `Row` inside `InspectorCard`.
#[must_use]
pub fn inspector_row(id: u64, gap: f32, children: Vec<LayoutNode>) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(id),
        direction: StackDirection::Row,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(gap)
            .with_wrap(true)
            .with_responsive(false),
        children,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::UnitFloat;
    use vstrem_i18n::I18nKey;

    use super::{BtnSpec, chip_row_4, dec_btn, filter_chip, inspector_row, slider_h, switch_atom};
    use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState};
    use crate::tree::LayoutNode;

    #[test]
    fn builds_semantic_template_widgets() {
        let spec = BtnSpec {
            id: 3,
            label: I18nKey::NavLive,
            icon: IconGlyph::Play,
            variant: DecoratorButtonVariant::PrimaryFilled,
        };
        let r = InteractionState::Resting;
        let row = inspector_row(
            1,
            8.0,
            vec![
                slider_h(2, I18nKey::SliderValueRole, UnitFloat::ONE, r),
                dec_btn(spec, r),
                switch_atom(4, I18nKey::AtomSwitchRole, true, r),
                filter_chip(5, I18nKey::NavAvatar, None, true),
            ],
        );
        assert!(matches!(row, LayoutNode::Box { children, .. } if children.len() == 4));
        let keys = [
            (11, I18nKey::NavLive),
            (12, I18nKey::NavAvatar),
            (13, I18nKey::NavFace),
            (14, I18nKey::NavSystem),
        ];
        if let LayoutNode::Box { children, .. } = chip_row_4(10, IconGlyph::PropsFx, keys) {
            assert_eq!(children.len(), 4);
            assert!(
                matches!(&children[0], LayoutNode::MaterialChip(c) if c.selected && c.icon == Some(IconGlyph::PropsFx))
            );
            assert!(
                matches!(&children[1], LayoutNode::MaterialChip(c) if !c.selected && c.icon.is_none())
            );
        }
    }
}
