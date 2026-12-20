//! Shared sub-navigation and aspect-ratio bar builders for `templates/` and `pages/`.

use vstrem_domain::AvatarSubView;
use vstrem_i18n::{I18nKey, PageI18nKey};

use super::widgets::{seg_item, subnav_group};
use crate::atoms::IconButton;
use crate::molecules::{NotchSpec, SegmentedItem, SliderKind, SliderMolecule};
use crate::organisms::FloatingToolbar;
use crate::roles::{IconGlyph, InteractionState, WidgetId};
use crate::tree::LayoutNode;

/// Declarative item specification for a toolbar button.
#[derive(Clone, Copy)]
pub struct ToolbarIconSpec {
    /// Stable widget identifier.
    pub id: u64,
    /// Localized accessible label key.
    pub label: I18nKey,
    /// Semantic icon glyph.
    pub icon: IconGlyph,
    /// Interaction state.
    pub state: InteractionState,
}

/// Builds a `FloatingToolbar` organism (`horizontal = true` or `false`) from icon specs.
#[must_use]
pub fn icon_toolbar_org(
    id: u64,
    label: I18nKey,
    horizontal: bool,
    specs: &[ToolbarIconSpec],
) -> LayoutNode {
    LayoutNode::FloatingToolbar(FloatingToolbar {
        id: WidgetId(id),
        label,
        horizontal,
        items: specs
            .iter()
            .map(|s| IconButton {
                id: WidgetId(s.id),
                label: s.label,
                icon: s.icon,
                state: s.state,
            })
            .collect(),
    })
}

const AVATAR_TABS: &[SegmentedItem] = &[
    seg_item(
        5005,
        I18nKey::Page(PageI18nKey::AvatarTabLibrary),
        IconGlyph::Avatar,
    ),
    seg_item(
        5006,
        I18nKey::Page(PageI18nKey::AvatarTabOscKalman),
        IconGlyph::Face,
    ),
    seg_item(
        5007,
        I18nKey::Page(PageI18nKey::AvatarTabBoneOffsets),
        IconGlyph::PropsFx,
    ),
    seg_item(
        5008,
        I18nKey::Page(PageI18nKey::AvatarTabSpringBones),
        IconGlyph::Wind,
    ),
];

/// Shared 4-segment `ExclusiveConnectedButtonGroup` sub-navigation for Destination 2 (`Avatar`).
#[must_use]
pub fn avatar_subnav(active: AvatarSubView, state: InteractionState) -> LayoutNode {
    let idx = match active {
        AvatarSubView::Library => 0,
        AvatarSubView::OscKalman => 1,
        AvatarSubView::BoneOffsets => 2,
        AvatarSubView::SpringBones => 3,
    };
    subnav_group(5004, AVATAR_TABS, idx, state)
}

/// 5-stop discrete notched aspect-ratio slider (`21:9` .. `9:16`) for `LiveStudio`.
#[must_use]
pub fn aspect_ratio_bar(selected_notch: usize, state: InteractionState) -> LayoutNode {
    let notch = |caption| NotchSpec {
        icon: IconGlyph::AspectRatio,
        caption: I18nKey::Page(caption),
    };
    LayoutNode::Slider(SliderMolecule {
        id: WidgetId(5160),
        label: I18nKey::Page(PageI18nKey::LiveAspectRatio),
        kind: SliderKind::DiscreteNotchedIcon {
            selected_index: selected_notch.min(4),
            notches: vec![
                notch(PageI18nKey::Ratio21x9),
                notch(PageI18nKey::Ratio16x9),
                notch(PageI18nKey::Ratio4x3),
                notch(PageI18nKey::Ratio1x1),
                notch(PageI18nKey::Ratio9x16),
            ],
        },
        state,
        scroll_wheel_first: true,
    })
}

#[cfg(test)]
mod tests {
    use vstrem_domain::AvatarSubView;

    use super::{aspect_ratio_bar, avatar_subnav};
    use crate::roles::InteractionState;
    use crate::tree::LayoutNode;

    #[test]
    fn builds_avatar_subnav_and_aspect_ratio_bar() {
        for (view, expected) in [
            (AvatarSubView::Library, 0),
            (AvatarSubView::OscKalman, 1),
            (AvatarSubView::BoneOffsets, 2),
            (AvatarSubView::SpringBones, 3),
        ] {
            let nav = avatar_subnav(view, InteractionState::Resting);
            assert!(matches!(
                nav,
                LayoutNode::SegmentedGroup(g) if g.items.len() == 4 && g.selected_index == expected
            ));
        }
        let bar = aspect_ratio_bar(99, InteractionState::Resting);
        assert!(matches!(bar, LayoutNode::Slider(_)));
        let tb = super::icon_toolbar_org(
            14,
            vstrem_i18n::I18nKey::NavLive,
            false,
            &[super::ToolbarIconSpec {
                id: 15,
                label: vstrem_i18n::I18nKey::NavLive,
                icon: crate::roles::IconGlyph::Camera,
                state: InteractionState::Resting,
            }],
        );
        assert!(
            matches!(tb, LayoutNode::FloatingToolbar(f) if !f.horizontal && f.items.len() == 1)
        );
    }
}
