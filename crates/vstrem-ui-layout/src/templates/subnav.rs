//! Shared sub-navigation and aspect-ratio bar builders for `templates/` and `pages/`.

use vstrem_domain::AvatarSubView;
use vstrem_i18n::{I18nKey, PageI18nKey};

use super::widgets::{filter_chip, inspector_row};
use crate::molecules::{NotchSpec, SliderKind, SliderMolecule};
use crate::roles::{IconGlyph, InteractionState, WidgetId};
use crate::tree::LayoutNode;

struct AvatarTabSpec {
    view: AvatarSubView,
    id: u64,
    key: PageI18nKey,
    icon: IconGlyph,
}

/// Shared 4-chip sub-navigation for Destination 2 (`Avatar`).
#[must_use]
pub fn avatar_subnav(active: AvatarSubView, _state: InteractionState) -> LayoutNode {
    let items = [
        AvatarTabSpec {
            view: AvatarSubView::Library,
            id: 5005,
            key: PageI18nKey::AvatarTabLibrary,
            icon: IconGlyph::Avatar,
        },
        AvatarTabSpec {
            view: AvatarSubView::OscKalman,
            id: 5006,
            key: PageI18nKey::AvatarTabOscKalman,
            icon: IconGlyph::Face,
        },
        AvatarTabSpec {
            view: AvatarSubView::BoneOffsets,
            id: 5007,
            key: PageI18nKey::AvatarTabBoneOffsets,
            icon: IconGlyph::PropsFx,
        },
        AvatarTabSpec {
            view: AvatarSubView::SpringBones,
            id: 5008,
            key: PageI18nKey::AvatarTabSpringBones,
            icon: IconGlyph::Wind,
        },
    ];
    let chips = items
        .into_iter()
        .map(|spec| {
            filter_chip(
                spec.id,
                I18nKey::Page(spec.key),
                Some(spec.icon),
                spec.view == active,
            )
        })
        .collect();
    inspector_row(5004, 0.0, chips)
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
        let nav = avatar_subnav(AvatarSubView::OscKalman, InteractionState::Resting);
        assert!(matches!(
            &nav,
            LayoutNode::Box { children, .. }
                if children.len() == 4
                    && matches!(&children[0], LayoutNode::MaterialChip(c) if !c.selected)
                    && matches!(&children[1], LayoutNode::MaterialChip(c) if c.selected)
        ));
        let bar = aspect_ratio_bar(99, InteractionState::Resting);
        assert!(matches!(bar, LayoutNode::Slider(_)));
    }
}
