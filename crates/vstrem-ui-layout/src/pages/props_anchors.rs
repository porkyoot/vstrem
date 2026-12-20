//! Declarative composition for Destination 5 — `Props & FX` (`screen-12-props-anchors`).

use vstrem_domain::{PropSlot, PropsFxSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PropsFxI18nKey};

use crate::templates::{
    self as w, BtnSpec, PropsFxViewProps, StagedRouteMeta, StagedScreenParts, StudioViewProps,
    ThumbSpec, build_staged_screen, exclusive_group, grid_2x2, media_thumb, seg_item, subnav_group,
};
use crate::{
    molecules::SegmentedItem,
    organisms::StageOverlayMode,
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState, MediaAspect, SurfaceRole},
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
    media_thumb(ThumbSpec {
        id,
        label: pkey(key),
        aspect: MediaAspect::Square1x1,
        badge: None,
        state,
    })
}

fn props_grid(pfx: &PropsFxViewProps, state: InteractionState) -> LayoutNode {
    let st = |id_str: &str, vis_idx: usize| {
        if pfx.selected_prop_id == id_str || pfx.visible_thumbs[vis_idx] {
            InteractionState::Selected
        } else {
            state
        }
    };
    grid_2x2(
        6202,
        [6205, 6220],
        SurfaceRole::InspectorCard,
        [
            prop_thumb(6203, PropsFxI18nKey::PropsThumbGlasses, st("glasses", 0)),
            prop_thumb(
                6204,
                PropsFxI18nKey::PropsThumbHeadphones,
                st("headphones", 1),
            ),
            prop_thumb(6206, PropsFxI18nKey::PropsThumbMic, st("mic", 2)),
            prop_thumb(6207, PropsFxI18nKey::PropsThumbPlushie, st("plushie", 3)),
        ],
    )
}

fn props_offset_badges(pfx: &PropsFxViewProps) -> LayoutNode {
    let off = pfx.local_offset_m;
    let active = off.iter().any(|v| v.abs() > 1e-4);
    w::badge(
        6219,
        pkey(PropsFxI18nKey::PropsOffsetX),
        format!("{:+.2}m · {:+.2}m · {:+.2}m", off[0], off[1], off[2]),
        active,
    )
}

fn props_gizmo_controls(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let pfx = &props.props_fx;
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
        exclusive_group(6214, &gizmo_modes, pfx.gizmo_mode.index()),
        w::slider_h(
            6218,
            pkey(PropsFxI18nKey::PropsUniformScale),
            pfx.uniform_scale,
            state,
        ),
        props_offset_badges(pfx),
    ]
}

fn screen_12_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let pfx = &props.props_fx;
    let is_rh = pfx.active_slot == PropSlot::RightHand;
    let is_head = pfx.active_slot == PropSlot::Head;
    let mut children = vec![
        w::dec_btn(
            BtnSpec {
                id: 6201,
                label: pkey(PropsFxI18nKey::PropsImportGlb),
                icon: IconGlyph::PropsFx,
                variant: DecoratorButtonVariant::PrimaryFilled,
            },
            state,
        ),
        props_grid(pfx, state),
    ];
    children.push(w::inspector_row(
        6208,
        4.0,
        vec![
            w::filter_chip(
                6209,
                pkey(PropsFxI18nKey::PropsAnchorRightHand),
                is_rh.then_some(IconGlyph::PropsFx),
                is_rh,
            ),
            w::filter_chip(
                6210,
                pkey(PropsFxI18nKey::PropsAnchorHead),
                is_head.then_some(IconGlyph::PropsFx),
                is_head,
            ),
        ],
    ));
    children.push(w::switch_atom(
        6213,
        pkey(PropsFxI18nKey::PropsPhysicsLag),
        pfx.physics_lag,
        state,
    ));
    children.extend(props_gizmo_controls(props, state));
    children
}

const SCREEN_12_META: StagedRouteMeta = StagedRouteMeta {
    route: StudioRoute::PropsFx(PropsFxSubView::PropsAnchors),
    inspector_title: pkey(PropsFxI18nKey::TabPropsAnchors),
    stage_overlay: StageOverlayMode::PropBoneGizmo,
    bottom_action: None,
};

/// Builds `screen-12-props-anchors` (`Props & FX` Sub-View 1).
#[must_use]
pub fn build_screen_12_props_anchors(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let parts = StagedScreenParts {
        subnav: props_fx_subnav(PropsFxSubView::PropsAnchors, state),
        inspector: screen_12_inspector(props, state),
    };
    build_staged_screen(props, forced, SCREEN_12_META, parts)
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
        assert!(matches!(
            props_grid(&fix.props_fx, InteractionState::Resting),
            crate::tree::LayoutNode::Box { children, .. } if children.len() == 2
        ));
        assert_eq!(
            props_gizmo_controls(&fix, InteractionState::Resting).len(),
            3
        );
        assert_eq!(
            screen_12_inspector(&fix, InteractionState::Resting).len(),
            7
        );
        let root = build_screen_12_props_anchors(&fix, None);
        let solved = solve_layout(&root, &d, 1440, 900)?;
        assert!(solved.controls.len() >= 4);
        Ok(())
    }
}
