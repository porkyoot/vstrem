//! Declarative composition for `screen-01-live-studio` (Destination 1 — `Live Studio`).

use vstrem_domain::StudioRoute;
use vstrem_i18n::{I18nKey, PageI18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{
    BtnSpec, aspect_ratio_bar, dec_btn, inspector_row, seg_group, switch_atom,
};
use crate::layout_box::BoxLayout;
use crate::molecules::{SegmentedItem, SliderKind, SliderMolecule};
use crate::organisms::{CielabRadialColorPicker, OrbitalDirectionSphere, StageOverlayMode};
use crate::roles::{
    DecoratorButtonVariant, IconGlyph, InteractionState, SegmentedGroupKind, SegmentedSeparator,
    SurfaceRole, WidgetId,
};
use crate::tree::{LayoutNode, StackDirection};

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

const fn pbtn(id: u64, key: PageI18nKey, selected: bool, state: InteractionState) -> LayoutNode {
    let variant = if selected {
        DecoratorButtonVariant::PrimaryFilled
    } else {
        DecoratorButtonVariant::Outlined
    };
    dec_btn(
        BtnSpec {
            id,
            label: pkey(key),
            icon: IconGlyph::Camera,
            variant,
        },
        state,
    )
}

const fn fxbtn(id: u64, key: PageI18nKey, state: InteractionState) -> LayoutNode {
    dec_btn(
        BtnSpec {
            id,
            label: pkey(key),
            icon: IconGlyph::Particles,
            variant: DecoratorButtonVariant::TertiaryExpressive,
        },
        state,
    )
}

fn build_live_inspector(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    let presets = inspector_row(
        5101,
        8.0,
        vec![
            pbtn(5102, PageI18nKey::LivePresetBust, true, state),
            pbtn(5103, PageI18nKey::LivePresetCloseUp, false, state),
            pbtn(5104, PageI18nKey::LivePresetFullBody, false, state),
            pbtn(5105, PageI18nKey::LivePresetDesk, false, state),
        ],
    );
    let props = inspector_row(
        5110,
        8.0,
        vec![
            switch_atom(
                5111,
                pkey(PageI18nKey::LivePropHeadphones),
                fixture.switch_checked,
                state,
            ),
            switch_atom(5112, pkey(PageI18nKey::LivePropMic), true, state),
            switch_atom(5113, pkey(PageI18nKey::LivePropGlasses), false, state),
        ],
    );
    let fx = inspector_row(
        5120,
        8.0,
        vec![
            fxbtn(5121, PageI18nKey::LiveFxConfetti, state),
            fxbtn(5122, PageI18nKey::LiveFxSparkles, state),
            fxbtn(5123, PageI18nKey::LiveFxSpotlight, state),
            fxbtn(5124, PageI18nKey::LiveFxHearts, state),
        ],
    );
    vec![presets, props, fx]
}

fn build_env_pod(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(5130),
        direction: StackDirection::Row,
        surface: SurfaceRole::FloatingToolbar,
        layout: BoxLayout::default().with_gap(12.0).with_wrap(true),
        children: vec![
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(5131),
                label: I18nKey::OrbitalSphereRole,
                direction: fixture.orbital_direction,
                state,
            }),
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(5132),
                label: I18nKey::OrbitalAzimuthLabel,
                direction: fixture.orbital_direction,
                state,
            }),
            LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
                id: WidgetId(5133),
                live_color: fixture.live_color,
                staged_color: fixture.staged_color,
                state,
            }),
            switch_atom(
                5134,
                pkey(PageI18nKey::LiveAutoScreenSync),
                fixture.switch_checked,
                state,
            ),
        ],
    }
}

fn build_telemetry_chip() -> LayoutNode {
    seg_group(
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
    )
}

fn build_camera_bar(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(5150),
        direction: StackDirection::Column,
        surface: SurfaceRole::FloatingToolbar,
        layout: BoxLayout::default().with_gap(8.0),
        children: vec![
            pbtn(5151, PageI18nKey::LiveCameraProjection, false, state),
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(5152),
                label: I18nKey::OrbitalElevationLabel,
                direction: fixture.orbital_direction,
                state,
            }),
            LayoutNode::Slider(SliderMolecule {
                id: WidgetId(5153),
                label: pkey(PageI18nKey::LiveCameraZoom),
                kind: SliderKind::VrStepperVertical {
                    value: fixture.slider_value,
                },
                state,
                scroll_wheel_first: true,
            }),
        ],
    }
}

/// Declaratively composes `screen-01-live-studio` inside `ShellLayout`.
#[must_use]
pub fn build_screen_01_live_studio(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::LiveStudio,
            inspector_title: pkey(PageI18nKey::ScreenLiveStudio),
            inspector_children: build_live_inspector(fixture, state),
            top_tabs: None,
            stage_overlay: StageOverlayMode::DirectOnAir,
            stage_pods: vec![
                build_env_pod(fixture, state),
                build_telemetry_chip(),
                build_camera_bar(fixture, state),
            ],
            stage_bottom: Some(aspect_ratio_bar(fixture.selected_notch, state)),
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_01_live_studio;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn screen_01_live_studio_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let solved = solve_layout(&build_screen_01_live_studio(&fix, None), &d, 1440, 900)?;
        assert!(solved.controls.len() >= 15);
        Ok(())
    }
}
