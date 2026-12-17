//! Declarative composition for Destination 3 — `Face` (`screen-07-face-eyes-blink`).

use vstrem_domain::{FaceSubView, StudioRoute, UnitFloat};
use vstrem_i18n::{FaceI18nKey, I18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_batch_b_helpers::{exclusive_group, ghost_slider, seg_item};
use super::pages_face_tracking::face_subnav;
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{inspector_row, slider_h, switch_atom};
use crate::molecules::SegmentedItem;
use crate::organisms::StageOverlayMode;
use crate::roles::{IconGlyph, InteractionState};
use crate::tree::LayoutNode;

const fn fkey(k: FaceI18nKey) -> I18nKey {
    I18nKey::Face(k)
}

const GAZE_MODES: &[SegmentedItem] = &[
    seg_item(5702, fkey(FaceI18nKey::GazeCamera), IconGlyph::Camera),
    seg_item(5703, fkey(FaceI18nKey::GazeCursor), IconGlyph::AspectRatio),
    seg_item(5704, fkey(FaceI18nKey::GazeMicroSaccades), IconGlyph::Face),
];

fn blink_and_clamp_nodes(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    vec![
        slider_h(
            5709,
            fkey(FaceI18nKey::BlinkInterval),
            fixture.live_wave_value,
            state,
        ),
        slider_h(
            5710,
            fkey(FaceI18nKey::BlinkSpeed),
            fixture.threshold_rule.threshold,
            state,
        ),
        ghost_slider(
            5711,
            fkey(FaceI18nKey::ClampBlinkLeft),
            fixture.live_wave_value,
            fixture.threshold_rule,
        ),
        ghost_slider(
            5712,
            fkey(FaceI18nKey::ClampBlinkRight),
            fixture.slider_value,
            fixture.threshold_rule,
        ),
        ghost_slider(
            5713,
            fkey(FaceI18nKey::ClampLookUpDown),
            UnitFloat::clamped(0.42),
            fixture.threshold_rule,
        ),
    ]
}

fn screen_07_inspector(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    let switches = inspector_row(
        5706,
        8.0,
        vec![
            switch_atom(
                5707,
                fkey(FaceI18nKey::AutoNaturalBlink),
                fixture.switch_checked,
                state,
            ),
            switch_atom(
                5708,
                fkey(FaceI18nKey::IndependentWinkLock),
                !fixture.switch_checked,
                state,
            ),
        ],
    );
    let mut nodes = vec![
        exclusive_group(5701, GAZE_MODES, fixture.selected_segment),
        slider_h(
            5705,
            fkey(FaceI18nKey::PupilClamp),
            fixture.slider_value,
            state,
        ),
        switches,
    ];
    nodes.extend(blink_and_clamp_nodes(fixture, state));
    nodes
}

/// Declaratively composes `screen-07-face-eyes-blink` inside `ShellLayout`.
#[must_use]
pub fn build_screen_07_face_eyes_blink(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let spec = ShellPageSpec {
        route: StudioRoute::Face(FaceSubView::EyesBlink),
        inspector_title: fkey(FaceI18nKey::TabEyesBlink),
        inspector_children: screen_07_inspector(fixture, state),
        top_tabs: Some(face_subnav(FaceSubView::EyesBlink, state)),
        stage_overlay: StageOverlayMode::FaceCloseUpGaze,
        stage_pods: Vec::new(),
        stage_bottom: None,
    };
    build_shell_layout(fixture, state, spec)
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_07_face_eyes_blink;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn screen_07_eyes_blink_includes_gaze_switches_and_vrm_clamps()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let solved = solve_layout(&build_screen_07_face_eyes_blink(&fix, None), &d, 1440, 900)?;
        assert!(solved.controls.iter().any(|c| c.id.0 == 5701));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5707));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5711));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5713));
        Ok(())
    }
}
