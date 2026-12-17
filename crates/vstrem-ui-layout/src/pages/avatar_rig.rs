//! Declarative composition for Destination 2 — `Avatar` (`screen-02` & `screen-03`).

use vstrem_domain::{AvatarSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::atoms::{IconButton, RoundedMediaThumbnail};
use crate::molecules::ExpressionDetectEditTile;
use crate::organisms::{FloatingToolbar, StageOverlayMode};
use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState, MediaAspect, WidgetId};
use crate::templates::StudioViewProps;
use crate::templates::{
    BtnSpec, avatar_subnav, badge, dec_btn, filter_chip, inspector_row, slider_h, switch_atom,
};
use crate::templates::{ShellPageSpec, build_shell_layout};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn screen_02_inspector(state: InteractionState) -> Vec<LayoutNode> {
    let filters = inspector_row(
        5202,
        8.0,
        vec![
            filter_chip(
                5203,
                pkey(PageI18nKey::AvatarFilterVrm10),
                Some(IconGlyph::Check),
                true,
            ),
            filter_chip(5204, pkey(PageI18nKey::AvatarFilterVrm0x), None, false),
        ],
    );
    let thumbs = inspector_row(
        5205,
        12.0,
        vec![
            LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
                id: WidgetId(5206),
                label: pkey(PageI18nKey::AvatarFilterVrm10),
                aspect: MediaAspect::Square1x1,
                badge: Some(I18nKey::StatusAvatarLoaded),
                state: InteractionState::Selected,
            }),
            LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
                id: WidgetId(5207),
                label: pkey(PageI18nKey::AvatarFilterVrm0x),
                aspect: MediaAspect::Square1x1,
                badge: Some(pkey(PageI18nKey::AvatarFilterVrm0x)),
                state,
            }),
        ],
    );
    let import = dec_btn(
        BtnSpec {
            id: 5201,
            label: pkey(PageI18nKey::AvatarImportVrm),
            icon: IconGlyph::Plus,
            variant: DecoratorButtonVariant::PrimaryFilled,
        },
        state,
    );
    vec![import, filters, thumbs]
}

/// Declaratively composes `screen-02-avatar-library` inside `ShellLayout`.
#[must_use]
pub fn build_screen_02_avatar_library(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let pedestal_bar = LayoutNode::FloatingToolbar(FloatingToolbar {
        id: WidgetId(5210),
        label: pkey(PageI18nKey::AvatarTurntablePlayPause),
        horizontal: true,
        items: vec![
            IconButton {
                id: WidgetId(5211),
                label: pkey(PageI18nKey::AvatarTurntableSpeed05x),
                icon: IconGlyph::Minus,
                state,
            },
            IconButton {
                id: WidgetId(5212),
                label: pkey(PageI18nKey::AvatarTurntablePlayPause),
                icon: IconGlyph::Play,
                state,
            },
            IconButton {
                id: WidgetId(5213),
                label: pkey(PageI18nKey::AvatarTurntableSpeed10x),
                icon: IconGlyph::Plus,
                state,
            },
        ],
    });
    let mut children = vec![avatar_subnav(AvatarSubView::Library, state)];
    children.extend(screen_02_inspector(state));
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::Library),
            inspector_title: pkey(PageI18nKey::AvatarTabLibrary),
            inspector_children: children,
            top_tabs: None,
            stage_overlay: StageOverlayMode::TurntablePedestal,
            stage_pods: vec![pedestal_bar],
            stage_bottom: None,
        },
    )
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

fn screen_03_channels(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    inspector_row(
        5306,
        8.0,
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
    )
}

fn screen_03_pods(props: &StudioViewProps) -> Vec<LayoutNode> {
    vec![
        filter_chip(
            5311,
            pkey(PageI18nKey::XrayLayerFilter),
            Some(IconGlyph::Avatar),
            true,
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
    let inspector_children = vec![
        avatar_subnav(AvatarSubView::OscKalman, state),
        badge(
            5301,
            pkey(PageI18nKey::OscStatusTitle),
            ":9000 · 90 Hz".to_owned(),
            true,
        ),
        screen_03_sources(),
        screen_03_channels(props, state),
        slider_h(
            5310,
            pkey(PageI18nKey::KalmanSmoothingTitle),
            props.slider_value,
            state,
        ),
    ];
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::OscKalman),
            inspector_title: pkey(PageI18nKey::AvatarTabOscKalman),
            inspector_children,
            top_tabs: None,
            stage_overlay: StageOverlayMode::XraySkeleton,
            stage_pods: screen_03_pods(props),
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_screen_02_avatar_library, build_screen_03_avatar_osc_kalman};
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_02_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        assert!(
            solve_layout(&build_screen_02_avatar_library(&fix, None), &d, 1440, 900)?
                .controls
                .len()
                >= 10
        );
        let solved_03 = solve_layout(
            &build_screen_03_avatar_osc_kalman(&fix, None),
            &d,
            1440,
            900,
        )?;
        assert!(solved_03.controls.len() >= 10);
        assert!(solved_03.controls.iter().any(|c| c.id.0 == 5312));
        Ok(())
    }
}
