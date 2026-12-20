//! Declarative composition for Destination 2 — `Avatar` (`screen-03-avatar-osc-kalman`).

use vstrem_domain::{AvatarSubView, StudioRoute};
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

fn screen_03_sources() -> LayoutNode {
    inspector_row(
        5302,
        8.0,
        vec![
            filter_chip(
                5303,
                pkey(PageI18nKey::OscSourceBabble),
                Some(IconGlyph::Face),
                true,
            ),
            filter_chip(
                5304,
                pkey(PageI18nKey::OscSourceMonado),
                Some(IconGlyph::Avatar),
                true,
            ),
            filter_chip(
                5305,
                pkey(PageI18nKey::OscSourceMediaPipe),
                Some(IconGlyph::Camera),
                false,
            ),
        ],
    )
}

fn screen_03_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let channels = tonal_module_card(
        5306,
        vec![
            switch_atom(5307, pkey(PageI18nKey::OscChannelBody), true, state),
            switch_atom(
                5308,
                pkey(PageI18nKey::OscChannelHands),
                props.switch_checked,
                state,
            ),
            switch_atom(5309, pkey(PageI18nKey::OscChannelFace), true, state),
        ],
    );
    vec![
        badge(
            5301,
            pkey(PageI18nKey::OscStatusTitle),
            ":9000 · 90 Hz".to_owned(),
            true,
        ),
        screen_03_sources(),
        channels,
        slider_h(
            5310,
            pkey(PageI18nKey::KalmanSmoothingTitle),
            props.slider_value,
            state,
        ),
        LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
            id: WidgetId(5312),
            label: pkey(PageI18nKey::BlendshapeMonitorTitle),
            live_intensity: props.live_wave_value,
            live_detected: props.live_detected,
            is_edit_target: true,
        }),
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
        Ok(())
    }
}
