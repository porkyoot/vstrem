//! Declarative composition for Destination 5 — `Props & FX` (`screen-12-props-anchors`).

use vstrem_domain::{PropsFxSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PropsFxI18nKey};

use crate::templates::StudioViewProps;
use crate::templates::{self as w, BtnSpec};
use crate::templates::{ShellPageSpec, build_shell_layout};
use crate::templates::{exclusive_group, seg_item, subnav_group};
use crate::{
    atoms::RoundedMediaThumbnail,
    molecules::SegmentedItem,
    organisms::StageOverlayMode,
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState, MediaAspect, WidgetId},
    tree::LayoutNode,
};

const fn pkey(k: PropsFxI18nKey) -> I18nKey {
    I18nKey::PropsFx(k)
}

const PROPS_FX_TABS: &[SegmentedItem] = &[
    seg_item(
        5051,
        pkey(PropsFxI18nKey::TabPropsAnchors),
        IconGlyph::PropsFx,
    ),
    seg_item(
        5052,
        pkey(PropsFxI18nKey::TabParticleFx),
        IconGlyph::Particles,
    ),
];

/// Shared 2-segment `ExclusiveConnectedButtonGroup` sub-navigation for Destination 5 (`Props & FX`).
#[must_use]
pub fn props_fx_subnav(active: PropsFxSubView, state: InteractionState) -> LayoutNode {
    let idx = match active {
        PropsFxSubView::PropsAnchors => 0,
        PropsFxSubView::ParticleFxCreator => 1,
    };
    subnav_group(5050, PROPS_FX_TABS, idx, state)
}

const fn prop_thumb(id: u64, key: PropsFxI18nKey, state: InteractionState) -> LayoutNode {
    LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
        id: WidgetId(id),
        label: pkey(key),
        aspect: MediaAspect::Square1x1,
        badge: None,
        state,
    })
}

fn props_grid(state: InteractionState) -> Vec<LayoutNode> {
    vec![
        w::inspector_row(
            6202,
            8.0,
            vec![
                prop_thumb(6203, PropsFxI18nKey::PropsThumbGlasses, state),
                prop_thumb(6204, PropsFxI18nKey::PropsThumbHeadphones, state),
            ],
        ),
        w::inspector_row(
            6205,
            8.0,
            vec![
                prop_thumb(6206, PropsFxI18nKey::PropsThumbMic, state),
                prop_thumb(6207, PropsFxI18nKey::PropsThumbPlushie, state),
            ],
        ),
    ]
}

fn props_offset_badges() -> LayoutNode {
    w::badge(
        6219,
        pkey(PropsFxI18nKey::PropsOffsetX),
        "+0.12m · -0.04m · +0.08m".to_owned(),
        true,
    )
}

fn props_gizmo_controls(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let gizmo_modes = [
        seg_item(
            6215,
            pkey(PropsFxI18nKey::PropsGizmoMove),
            IconGlyph::PropsFx,
        ),
        seg_item(
            6216,
            pkey(PropsFxI18nKey::PropsGizmoScale),
            IconGlyph::Camera,
        ),
        seg_item(
            6217,
            pkey(PropsFxI18nKey::PropsGizmoMoveScale),
            IconGlyph::PropsFx,
        ),
    ];
    vec![
        exclusive_group(6214, &gizmo_modes, props.selected_segment),
        w::slider_h(
            6218,
            pkey(PropsFxI18nKey::PropsUniformScale),
            props.slider_value,
            state,
        ),
        props_offset_badges(),
    ]
}

fn screen_12_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let mut children = vec![w::dec_btn(
        BtnSpec {
            id: 6201,
            label: pkey(PropsFxI18nKey::PropsImportGlb),
            icon: IconGlyph::PropsFx,
            variant: DecoratorButtonVariant::PrimaryFilled,
        },
        state,
    )];
    children.extend(props_grid(state));
    children.push(w::inspector_row(
        6208,
        4.0,
        vec![
            w::filter_chip(
                6209,
                pkey(PropsFxI18nKey::PropsAnchorRightHand),
                Some(IconGlyph::PropsFx),
                true,
            ),
            w::filter_chip(6210, pkey(PropsFxI18nKey::PropsAnchorHead), None, false),
        ],
    ));
    children.push(w::switch_atom(
        6213,
        pkey(PropsFxI18nKey::PropsPhysicsLag),
        props.switch_checked,
        state,
    ));
    children.extend(props_gizmo_controls(props, state));
    children
}

/// Builds `screen-12-props-anchors` (`Props & FX` Sub-View 1).
#[must_use]
pub fn build_screen_12_props_anchors(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::PropsFx(PropsFxSubView::PropsAnchors),
            inspector_title: pkey(PropsFxI18nKey::TabPropsAnchors),
            inspector_children: screen_12_inspector(props, state),
            top_tabs: Some(props_fx_subnav(PropsFxSubView::PropsAnchors, state)),
            stage_overlay: StageOverlayMode::PropBoneGizmo,
            stage_pods: vec![],
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{
        build_screen_12_props_anchors, props_gizmo_controls, props_grid, screen_12_inspector,
    };
    use crate::roles::InteractionState;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_12_props_anchors_solves_without_xray_violations()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        assert_eq!(props_grid(InteractionState::Resting).len(), 2);
        assert_eq!(
            props_gizmo_controls(&fix, InteractionState::Resting).len(),
            3
        );
        assert_eq!(
            screen_12_inspector(&fix, InteractionState::Resting).len(),
            8
        );
        let root = build_screen_12_props_anchors(&fix, None);
        let solved = solve_layout(&root, &d, 1440, 900)?;
        assert!(solved.controls.len() >= 4);
        Ok(())
    }
}
