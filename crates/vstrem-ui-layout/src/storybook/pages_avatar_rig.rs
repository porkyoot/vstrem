//! Declarative composition for Destination 2 — `Avatar` (`screen-02` & `screen-03`).

use vstrem_domain::{AvatarSubView, I18nKey, PageI18nKey, StudioRoute};

use super::fixtures::StoryFixtureState;
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{
    BtnSpec, avatar_subnav, dec_btn, filter_chip, inspector_row, slider_h, switch_atom,
};
use crate::atoms::{IconButton, RoundedMediaThumbnail, TelemetryBadge};
use crate::molecules::ExpressionDetectEditTile;
use crate::organisms::{FloatingToolbar, StageOverlayMode};
use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState, MediaAspect, WidgetId};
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
    fixture: &StoryFixtureState,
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
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::Library),
            inspector_title: pkey(PageI18nKey::AvatarTabLibrary),
            inspector_children: screen_02_inspector(state),
            top_tabs: Some(avatar_subnav(AvatarSubView::Library, state)),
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

fn screen_03_channels(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    inspector_row(
        5306,
        8.0,
        vec![
            switch_atom(5307, pkey(PageI18nKey::OscChannelBody), true, state),
            switch_atom(
                5308,
                pkey(PageI18nKey::OscChannelHands),
                fixture.switch_checked,
                state,
            ),
            switch_atom(5309, pkey(PageI18nKey::OscChannelFace), true, state),
        ],
    )
}

/// Declaratively composes `screen-03-avatar-osc-kalman` inside `ShellLayout`.
#[must_use]
pub fn build_screen_03_avatar_osc_kalman(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let inspector_children = vec![
        LayoutNode::TelemetryBadge(TelemetryBadge {
            id: WidgetId(5301),
            label: pkey(PageI18nKey::OscStatusTitle),
            value_text: ":9000 · 90 Hz".to_owned(),
            active: true,
        }),
        screen_03_sources(),
        screen_03_channels(fixture, state),
        slider_h(
            5310,
            pkey(PageI18nKey::KalmanSmoothingTitle),
            fixture.slider_value,
            state,
        ),
    ];
    let stage_pods = vec![
        filter_chip(
            5311,
            pkey(PageI18nKey::XrayLayerFilter),
            Some(IconGlyph::Avatar),
            true,
        ),
        LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
            id: WidgetId(5312),
            label: pkey(PageI18nKey::BlendshapeMonitorTitle),
            live_intensity: fixture.live_wave_value,
            live_detected: fixture.live_detected,
            is_edit_target: true,
        }),
    ];
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::OscKalman),
            inspector_title: pkey(PageI18nKey::AvatarTabOscKalman),
            inspector_children,
            top_tabs: Some(avatar_subnav(AvatarSubView::OscKalman, state)),
            stage_overlay: StageOverlayMode::XraySkeleton,
            stage_pods,
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_screen_02_avatar_library, build_screen_03_avatar_osc_kalman};
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn screen_02_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &p, &d);
        assert!(
            solve_layout(&build_screen_02_avatar_library(&fix, None), &d, 1440, 900)?
                .controls
                .len()
                >= 10
        );
        assert!(
            solve_layout(
                &build_screen_03_avatar_osc_kalman(&fix, None),
                &d,
                1440,
                900
            )?
            .controls
            .len()
                >= 10
        );
        Ok(())
    }
}
