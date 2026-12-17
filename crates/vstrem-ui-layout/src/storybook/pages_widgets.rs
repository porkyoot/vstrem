//! Shared parsimonious builder helpers for Batch A (`screen-01`..`05`) pages.

use vstrem_domain::{AvatarSubView, UnitFloat};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::atoms::{DecoratorButton, M3ChipKind, MaterialChip, TelemetryBadge, UnambiguousSwitch};
use crate::layout_box::BoxLayout;
use crate::molecules::{
    NotchSpec, SegmentedGroupMolecule, SegmentedItem, SliderKind, SliderMolecule,
};
use crate::roles::{
    DecoratorButtonVariant, IconGlyph, InteractionState, SegmentedGroupKind, SurfaceRole, WidgetId,
};
use crate::tree::{LayoutNode, StackDirection};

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

/// Shared 4-segment `ExclusiveConnectedButtonGroup` sub-navigation for Destination 2 (`Avatar`).
#[must_use]
pub fn avatar_subnav(active: AvatarSubView, state: InteractionState) -> LayoutNode {
    let selected_index = match active {
        AvatarSubView::Library => 0,
        AvatarSubView::OscKalman => 1,
        AvatarSubView::BoneOffsets => 2,
        AvatarSubView::SpringBones => 3,
    };
    LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
        id: WidgetId(5004),
        role_label: I18nKey::SegmentedGroupRole,
        kind: SegmentedGroupKind::ExclusiveConnected,
        items: vec![
            SegmentedItem {
                id: WidgetId(5005),
                label: I18nKey::Page(PageI18nKey::AvatarTabLibrary),
                icon: IconGlyph::Avatar,
            },
            SegmentedItem {
                id: WidgetId(5006),
                label: I18nKey::Page(PageI18nKey::AvatarTabOscKalman),
                icon: IconGlyph::Face,
            },
            SegmentedItem {
                id: WidgetId(5007),
                label: I18nKey::Page(PageI18nKey::AvatarTabBoneOffsets),
                icon: IconGlyph::PropsFx,
            },
            SegmentedItem {
                id: WidgetId(5008),
                label: I18nKey::Page(PageI18nKey::AvatarTabSpringBones),
                icon: IconGlyph::Wind,
            },
        ],
        selected_index,
        state,
    })
}

/// 5-stop discrete notched aspect-ratio slider (`21:9` .. `9:16`) for `LiveStudio`.
#[must_use]
pub fn aspect_ratio_bar(selected_notch: usize, state: InteractionState) -> LayoutNode {
    LayoutNode::Slider(SliderMolecule {
        id: WidgetId(5160),
        label: I18nKey::Page(PageI18nKey::LiveAspectRatio),
        kind: SliderKind::DiscreteNotchedIcon {
            selected_index: selected_notch.min(4),
            notches: vec![
                NotchSpec {
                    icon: IconGlyph::AspectRatio,
                    caption: I18nKey::Page(PageI18nKey::Ratio21x9),
                },
                NotchSpec {
                    icon: IconGlyph::AspectRatio,
                    caption: I18nKey::Page(PageI18nKey::Ratio16x9),
                },
                NotchSpec {
                    icon: IconGlyph::AspectRatio,
                    caption: I18nKey::Page(PageI18nKey::Ratio4x3),
                },
                NotchSpec {
                    icon: IconGlyph::AspectRatio,
                    caption: I18nKey::Page(PageI18nKey::Ratio1x1),
                },
                NotchSpec {
                    icon: IconGlyph::AspectRatio,
                    caption: I18nKey::Page(PageI18nKey::Ratio9x16),
                },
            ],
        },
        state,
        scroll_wheel_first: true,
    })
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
        layout: BoxLayout::default().with_gap(gap).with_wrap(true),
        children,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::UnitFloat;
    use vstrem_i18n::I18nKey;

    use super::{BtnSpec, dec_btn, filter_chip, inspector_row, slider_h, switch_atom};
    use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState};

    #[test]
    fn helpers_construct_expected_layout_nodes() {
        let row = inspector_row(
            1,
            8.0,
            vec![
                slider_h(
                    2,
                    I18nKey::SliderValueRole,
                    UnitFloat::ONE,
                    InteractionState::Resting,
                ),
                dec_btn(
                    BtnSpec {
                        id: 3,
                        label: I18nKey::NavLive,
                        icon: IconGlyph::Play,
                        variant: DecoratorButtonVariant::PrimaryFilled,
                    },
                    InteractionState::Resting,
                ),
                switch_atom(4, I18nKey::AtomSwitchRole, true, InteractionState::Resting),
                filter_chip(5, I18nKey::NavAvatar, None, true),
            ],
        );
        assert!(matches!(row, crate::tree::LayoutNode::Box { .. }));
    }
}
