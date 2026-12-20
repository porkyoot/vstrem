//! Declarative composition for Destination 2 — `Avatar` (`screen-03-avatar-osc-kalman`).

use vstrem_domain::{AvatarSubView, OscChannel, StudioRoute, TrackingProtocol, UnitFloat};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::molecules::ExpressionDetectEditTile;
use crate::organisms::StageOverlayMode;
use crate::roles::{IconGlyph, InteractionState, WidgetId};
use crate::templates::{
    ShellPageSpec, StageOverlaySlots, StudioViewProps, avatar_subnav, badge, build_shell_layout,
    filter_chip, inspector_row, slider_h, switch_atom, tonal_module_card,
};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn screen_03_sources(props: &StudioViewProps) -> LayoutNode {
    let proto = props.tracking.osc_protocol;
    inspector_row(
        5302,
        8.0,
        vec![
            filter_chip(
                5303,
                pkey(PageI18nKey::OscSourceBabble),
                Some(IconGlyph::Face),
                proto == TrackingProtocol::VrcftV2,
            ),
            filter_chip(
                5304,
                pkey(PageI18nKey::OscSourceMonado),
                Some(IconGlyph::Avatar),
                proto == TrackingProtocol::Vmc,
            ),
            filter_chip(
                5305,
                pkey(PageI18nKey::OscSourceMediaPipe),
                Some(IconGlyph::Camera),
                props.tracking.osc_receiving && proto == TrackingProtocol::None,
            ),
        ],
    )
}

fn screen_03_channels(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    let mask = props.tracking.osc_channels;
    tonal_module_card(
        5306,
        vec![
            switch_atom(
                5307,
                pkey(PageI18nKey::OscChannelBody),
                mask.is_enabled(OscChannel::Body),
                state,
            ),
            switch_atom(
                5308,
                pkey(PageI18nKey::OscChannelHands),
                mask.is_enabled(OscChannel::Hands),
                state,
            ),
            switch_atom(
                5309,
                pkey(PageI18nKey::OscChannelFace),
                mask.is_enabled(OscChannel::Face),
                state,
            ),
        ],
    )
}

fn screen_03_blendshape_tile(props: &StudioViewProps) -> LayoutNode {
    let tr = &props.tracking;
    let jaw = tr.jaw_open_live.get();
    let brow = tr.brow_inner_up_live.get();
    let monitor_live = UnitFloat::clamped(jaw.max(brow).max(props.live_wave_value.get()));
    let monitor_detected = tr.jaw_rule.is_triggered(tr.jaw_open_live)
        || tr.brow_rule.is_triggered(tr.brow_inner_up_live)
        || props.live_detected;
    LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
        id: WidgetId(5312),
        label: pkey(PageI18nKey::BlendshapeMonitorTitle),
        live_intensity: monitor_live,
        live_detected: monitor_detected,
        is_edit_target: true,
    })
}

fn screen_03_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let tr = &props.tracking;
    vec![
        badge(
            5301,
            pkey(PageI18nKey::OscStatusTitle),
            tr.osc_badge_text.clone(),
            tr.osc_receiving,
        ),
        screen_03_sources(props),
        screen_03_channels(props, state),
        slider_h(
            5310,
            pkey(PageI18nKey::KalmanSmoothingTitle),
            tr.kalman_smoothing,
            state,
        ),
        screen_03_blendshape_tile(props),
    ]
}

/// Declaratively composes `screen-03-avatar-osc-kalman` inside `ShellLayout`.
#[must_use]
pub fn build_screen_03_avatar_osc_kalman(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let layer_chip = filter_chip(
        5311,
        pkey(PageI18nKey::XrayLayerFilter),
        Some(IconGlyph::Avatar),
        true,
    );
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::OscKalman),
            inspector_title: pkey(PageI18nKey::AvatarTabOscKalman),
            inspector_children: screen_03_inspector(props, state),
            stage_overlay: StageOverlayMode::XraySkeleton,
            overlays: StageOverlaySlots {
                top_left: Some(avatar_subnav(AvatarSubView::OscKalman, state)),
                top_right: None,
                right_center: Some(layer_chip),
                bottom_center: None,
            },
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_03_avatar_osc_kalman;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_03_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        let solved_03 = solve_layout(
            &build_screen_03_avatar_osc_kalman(&fix, None),
            &d,
            1600,
            1000,
        )?;
        assert!(solved_03.controls.len() >= 10);
        assert!(solved_03.controls.iter().any(|c| c.id.0 == 5312));
        let mut by_brow = fix.clone();
        by_brow.tracking.brow_inner_up_live = vstrem_domain::UnitFloat::ONE;
        assert!(matches!(
            super::screen_03_blendshape_tile(&by_brow),
            crate::tree::LayoutNode::ExpressionDetectEditTile(t) if t.live_detected
        ));
        let mut by_wave = fix;
        by_wave.live_detected = true;
        assert!(matches!(
            super::screen_03_blendshape_tile(&by_wave),
            crate::tree::LayoutNode::ExpressionDetectEditTile(t) if t.live_detected
        ));
        Ok(())
    }
}
