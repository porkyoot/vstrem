//! Declarative composition for Destination 2 — `Avatar` (`screen-04-avatar-bone-offsets`).

use vstrem_domain::{AvatarSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::atoms::{LocalizedTemplate, TelemetryBadge};
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::molecules::SegmentedItem;
use crate::organisms::StageOverlayMode;
use crate::roles::{
    DecoratorButtonVariant, IconGlyph, InteractionState, SegmentedGroupKind, SurfaceRole, WidgetId,
};
use crate::templates::{
    BtnSpec, ShellPageSpec, StudioViewProps, avatar_subnav, build_shell_layout, dec_btn, seg_group,
    slider_h, switch_atom,
};
use crate::tree::{LayoutNode, StackDirection};

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn screen_04_resets(state: InteractionState) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(5409),
        direction: StackDirection::Column,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(8.0)
            .with_responsive(false),
        children: vec![
            dec_btn(
                BtnSpec {
                    id: 5410,
                    label: pkey(PageI18nKey::BoneResetSelected),
                    icon: IconGlyph::Discard,
                    variant: DecoratorButtonVariant::Outlined,
                },
                state,
            ),
            dec_btn(
                BtnSpec {
                    id: 5411,
                    label: pkey(PageI18nKey::BoneResetAll),
                    icon: IconGlyph::Discard,
                    variant: DecoratorButtonVariant::TertiaryExpressive,
                },
                state,
            ),
        ],
    }
}

fn gizmo_mode_group(selected_segment: usize) -> LayoutNode {
    seg_group(
        5402,
        SegmentedGroupKind::ExclusiveConnected,
        vec![
            SegmentedItem {
                id: WidgetId(5403),
                label: pkey(PageI18nKey::BoneGizmoModeRotate),
                icon: IconGlyph::AspectRatio,
            },
            SegmentedItem {
                id: WidgetId(5404),
                label: pkey(PageI18nKey::BoneGizmoModeTranslate),
                icon: IconGlyph::PropsFx,
            },
        ],
        selected_segment % 2,
    )
}

fn screen_04_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    vec![
        switch_atom(
            5401,
            pkey(PageI18nKey::BoneMirrorSymmetry),
            props.switch_checked,
            state,
        ),
        gizmo_mode_group(props.selected_segment),
        LayoutNode::TelemetryBadge(TelemetryBadge {
            id: WidgetId(5405),
            label: pkey(PageI18nKey::BoneSelectorTitle),
            value_text: String::new(),
            value_template: Some(LocalizedTemplate::new(
                pkey(PageI18nKey::BoneOffsetReadout),
                &[("base", "0.0"), ("delta", "4.5")],
            )),
            active: true,
        }),
        slider_h(
            5406,
            pkey(PageI18nKey::BoneOffsetX),
            props.slider_value,
            state,
        ),
        slider_h(
            5407,
            pkey(PageI18nKey::BoneOffsetY),
            props.live_wave_value,
            state,
        ),
        slider_h(
            5408,
            pkey(PageI18nKey::BoneOffsetZ),
            props.threshold_rule.threshold,
            state,
        ),
        screen_04_resets(state),
    ]
}

/// Declaratively composes `screen-04-avatar-bone-offsets` inside `ShellLayout`.
#[must_use]
pub fn build_screen_04_avatar_bone_offsets(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let mut children = vec![avatar_subnav(AvatarSubView::BoneOffsets, state)];
    children.extend(screen_04_inspector(props, state));
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::BoneOffsets),
            inspector_title: pkey(PageI18nKey::AvatarTabBoneOffsets),
            inspector_children: children,
            top_tabs: None,
            stage_overlay: StageOverlayMode::SphericalBoneGizmo,
            stage_pods: vec![],
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_screen_04_avatar_bone_offsets, gizmo_mode_group};
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;
    use crate::tree::LayoutNode;

    #[test]
    fn screen_04_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let props = StudioViewProps::default_with_tokens(&p, &d);
        let solved = solve_layout(
            &build_screen_04_avatar_bone_offsets(&props, None),
            &d,
            1440,
            900,
        )?;
        assert!(solved.controls.len() >= 10);
        assert!(matches!(
            gizmo_mode_group(5),
            LayoutNode::SegmentedGroup(g) if g.selected_index == 1
        ));
        Ok(())
    }
}
