//! Declarative composition for Destination 2 — `Avatar` (`screen-04-avatar-bone-offsets`).

use vstrem_domain::{AvatarSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::molecules::SegmentedItem;
use crate::organisms::StageOverlayMode;
use crate::roles::{
    DecoratorButtonVariant, IconGlyph, InteractionState, SegmentedGroupKind, WidgetId,
};
use crate::templates::{
    BtnSpec, StagedRouteMeta, StagedScreenParts, StudioViewProps, avatar_subnav,
    bone_rad_to_slider, build_staged_screen, dec_btn, seg_group, slider_h, switch_atom,
    templated_badge, tonal_module_card,
};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn screen_04_resets(state: InteractionState) -> LayoutNode {
    tonal_module_card(
        5409,
        vec![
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
    )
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
    let off = props.tracking.bone_offset_rad;
    let xyz_deg = format!(
        "{:+.0}°,{:+.0}°,{:+.0}°",
        off[0].to_degrees(),
        off[1].to_degrees(),
        off[2].to_degrees()
    );
    let bone_label = props.tracking.selected_bone.label();
    vec![
        switch_atom(
            5401,
            pkey(PageI18nKey::BoneMirrorSymmetry),
            props.tracking.bone_mirror_symmetry,
            state,
        ),
        gizmo_mode_group(props.tracking.bone_gizmo_mode.index()),
        templated_badge(
            5405,
            pkey(PageI18nKey::BoneSelectorTitle),
            pkey(PageI18nKey::BoneOffsetReadout),
            &[("base", bone_label), ("delta", &xyz_deg)],
        ),
        slider_h(
            5406,
            pkey(PageI18nKey::BoneOffsetX),
            bone_rad_to_slider(off[0]),
            state,
        ),
        slider_h(
            5407,
            pkey(PageI18nKey::BoneOffsetY),
            bone_rad_to_slider(off[1]),
            state,
        ),
        slider_h(
            5408,
            pkey(PageI18nKey::BoneOffsetZ),
            bone_rad_to_slider(off[2]),
            state,
        ),
        screen_04_resets(state),
    ]
}

const SCREEN_04_META: StagedRouteMeta = StagedRouteMeta {
    route: StudioRoute::Avatar(AvatarSubView::BoneOffsets),
    inspector_title: pkey(PageI18nKey::AvatarTabBoneOffsets),
    stage_overlay: StageOverlayMode::SphericalBoneGizmo,
    bottom_action: None,
};

/// Declaratively composes `screen-04-avatar-bone-offsets` inside `ShellLayout`.
#[must_use]
pub fn build_screen_04_avatar_bone_offsets(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let parts = StagedScreenParts {
        subnav: avatar_subnav(AvatarSubView::BoneOffsets, state),
        inspector: screen_04_inspector(props, state),
    };
    build_staged_screen(props, forced, SCREEN_04_META, parts)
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
            1600,
            1000,
        )?;
        assert!(solved.controls.len() >= 10);
        assert!(matches!(
            gizmo_mode_group(5),
            LayoutNode::SegmentedGroup(g) if g.selected_index == 1
        ));
        Ok(())
    }
}
