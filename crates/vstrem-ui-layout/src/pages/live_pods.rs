//! Helper pods and toolbars for `screen-01-live-studio`.

use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::atoms::IconButton;
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::molecules::SegmentedItem;
use crate::roles::{
    IconGlyph, InteractionState, SegmentedGroupKind, SegmentedSeparator, SurfaceRole, WidgetId,
};
use crate::templates::{StudioViewProps, aspect_ratio_bar, seg_group};
use crate::tree::{LayoutNode, StackDirection};

struct ToolbarBtn {
    id: u64,
    key: PageI18nKey,
    icon: IconGlyph,
}

const PRESET_BTNS: [ToolbarBtn; 4] = [
    ToolbarBtn {
        id: 5102,
        key: PageI18nKey::LivePresetBust,
        icon: IconGlyph::Camera,
    },
    ToolbarBtn {
        id: 5103,
        key: PageI18nKey::LivePresetCloseUp,
        icon: IconGlyph::Face,
    },
    ToolbarBtn {
        id: 5104,
        key: PageI18nKey::LivePresetFullBody,
        icon: IconGlyph::Avatar,
    },
    ToolbarBtn {
        id: 5105,
        key: PageI18nKey::LivePresetDesk,
        icon: IconGlyph::PropsFx,
    },
];

const FX_BTNS: [ToolbarBtn; 4] = [
    ToolbarBtn {
        id: 5121,
        key: PageI18nKey::LiveFxConfetti,
        icon: IconGlyph::Particles,
    },
    ToolbarBtn {
        id: 5122,
        key: PageI18nKey::LiveFxSparkles,
        icon: IconGlyph::Light,
    },
    ToolbarBtn {
        id: 5123,
        key: PageI18nKey::LiveFxSpotlight,
        icon: IconGlyph::Ambiance,
    },
    ToolbarBtn {
        id: 5124,
        key: PageI18nKey::LiveFxHearts,
        icon: IconGlyph::Face,
    },
];

fn icon_toolbar(
    id: u64,
    btns: &[ToolbarBtn; 4],
    select_first: bool,
    state: InteractionState,
) -> LayoutNode {
    LayoutNode::FloatingToolbar(crate::organisms::FloatingToolbar {
        id: WidgetId(id),
        label: I18nKey::Page(btns[0].key),
        horizontal: true,
        items: btns
            .iter()
            .enumerate()
            .map(|(idx, b)| IconButton {
                id: WidgetId(b.id),
                label: I18nKey::Page(b.key),
                icon: b.icon,
                state: if select_first && idx == 0 {
                    InteractionState::Selected
                } else {
                    state
                },
            })
            .collect(),
    })
}

pub fn build_live_toolbars(state: InteractionState) -> (LayoutNode, LayoutNode) {
    (
        icon_toolbar(5101, &PRESET_BTNS, true, state),
        icon_toolbar(5120, &FX_BTNS, false, state),
    )
}

pub fn row_box(id: u64, surface: SurfaceRole, children: Vec<LayoutNode>) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(id),
        direction: StackDirection::Row,
        surface,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(8.0)
            .with_responsive(false),
        children,
    }
}

pub fn build_bottom_stage_bar(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    let chip = seg_group(
        5140,
        SegmentedGroupKind::CustomChip(SegmentedSeparator::SplitCut),
        vec![
            SegmentedItem {
                id: WidgetId(5141),
                label: I18nKey::StatusPipeWireLive,
                icon: IconGlyph::Camera,
            },
            SegmentedItem {
                id: WidgetId(5142),
                label: I18nKey::PipFpsLabel,
                icon: IconGlyph::Play,
            },
            SegmentedItem {
                id: WidgetId(5143),
                label: I18nKey::StatusOscReceiving,
                icon: IconGlyph::Face,
            },
        ],
        0,
    );
    let chip_wrap = LayoutNode::Box {
        id: WidgetId(5024),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(0.0)
            .with_responsive(false),
        children: vec![chip],
    };
    row_box(
        5149,
        SurfaceRole::Canvas,
        vec![aspect_ratio_bar(props.selected_notch, state), chip_wrap],
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{FX_BTNS, PRESET_BTNS, build_bottom_stage_bar, icon_toolbar};
    use crate::roles::InteractionState;
    use crate::templates::StudioViewProps;
    use crate::tree::LayoutNode;

    #[test]
    fn builds_live_pods_and_bottom_bar() -> Result<(), vstrem_tokens::TokenError> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let props = StudioViewProps::default_with_tokens(&p, &d);
        assert!(matches!(
            icon_toolbar(1, &PRESET_BTNS, true, InteractionState::Resting),
            LayoutNode::FloatingToolbar(tb)
                if tb.items[0].state == InteractionState::Selected
                    && tb.items[1].state == InteractionState::Resting
        ));
        assert!(matches!(
            icon_toolbar(2, &FX_BTNS, false, InteractionState::Resting),
            LayoutNode::FloatingToolbar(tb) if tb.items[0].state == InteractionState::Resting
        ));
        assert!(matches!(
            build_bottom_stage_bar(&props, InteractionState::Resting),
            LayoutNode::Box { .. }
        ));
        Ok(())
    }
}
