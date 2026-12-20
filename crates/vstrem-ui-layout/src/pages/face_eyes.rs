//! Declarative composition for Destination 3 — `Face` (`screen-07-face-eyes-blink`).

use vstrem_domain::{AutoBlinkMode, FaceSubView, StudioRoute, WinkState};
use vstrem_i18n::{FaceI18nKey, I18nKey};

use super::face_tracking::face_subnav;
use crate::molecules::SegmentedItem;
use crate::organisms::StageOverlayMode;
use crate::roles::{IconGlyph, InteractionState};
use crate::templates::StudioViewProps;
use crate::templates::{ShellPageSpec, StageOverlaySlots, build_shell_layout};
use crate::templates::{exclusive_group, ghost_slider, seg_item};
use crate::templates::{inspector_row, slider_h, switch_atom};
use crate::tree::LayoutNode;

const fn fkey(k: FaceI18nKey) -> I18nKey {
    I18nKey::Face(k)
}

const GAZE_MODES: &[SegmentedItem] = &[
    seg_item(5702, fkey(FaceI18nKey::GazeCamera), IconGlyph::Camera),
    seg_item(5703, fkey(FaceI18nKey::GazeCursor), IconGlyph::AspectRatio),
    seg_item(5704, fkey(FaceI18nKey::GazeMicroSaccades), IconGlyph::Face),
];

fn blink_and_clamp_nodes(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let tr = &props.tracking;
    vec![
        slider_h(
            5709,
            fkey(FaceI18nKey::BlinkInterval),
            props.live_wave_value,
            state,
        ),
        slider_h(
            5710,
            fkey(FaceI18nKey::BlinkSpeed),
            props.threshold_rule.threshold,
            state,
        ),
        ghost_slider(
            5711,
            fkey(FaceI18nKey::ClampBlinkLeft),
            tr.blink_left_live,
            props.threshold_rule,
        ),
        ghost_slider(
            5712,
            fkey(FaceI18nKey::ClampBlinkRight),
            tr.blink_right_live,
            props.threshold_rule,
        ),
        ghost_slider(
            5713,
            fkey(FaceI18nKey::ClampLookUpDown),
            tr.eye_y_live,
            props.threshold_rule,
        ),
    ]
}

fn screen_07_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let tr = &props.tracking;
    let switches = inspector_row(
        5706,
        8.0,
        vec![
            switch_atom(
                5707,
                fkey(FaceI18nKey::AutoNaturalBlink),
                tr.auto_blink == AutoBlinkMode::Enabled,
                state,
            ),
            switch_atom(
                5708,
                fkey(FaceI18nKey::IndependentWinkLock),
                tr.wink != WinkState::None,
                state,
            ),
        ],
    );
    let mut nodes = vec![
        exclusive_group(5701, GAZE_MODES, tr.gaze_mode.index()),
        slider_h(5705, fkey(FaceI18nKey::PupilClamp), tr.eye_dilation, state),
        switches,
    ];
    nodes.extend(blink_and_clamp_nodes(props, state));
    nodes
}

/// Declaratively composes `screen-07-face-eyes-blink` inside `ShellLayout`.
#[must_use]
pub fn build_screen_07_face_eyes_blink(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let spec = ShellPageSpec {
        route: StudioRoute::Face(FaceSubView::EyesBlink),
        inspector_title: fkey(FaceI18nKey::TabEyesBlink),
        inspector_children: screen_07_inspector(props, state),
        stage_overlay: StageOverlayMode::FaceCloseUpGaze,
        overlays: StageOverlaySlots {
            top_left: Some(face_subnav(FaceSubView::EyesBlink, state)),
            top_right: None,
            right_center: None,
            bottom_center: None,
        },
    };
    build_shell_layout(props, state, spec)
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_07_face_eyes_blink;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_07_eyes_blink_includes_gaze_switches_and_vrm_clamps()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        let solved = solve_layout(&build_screen_07_face_eyes_blink(&fix, None), &d, 1440, 900)?;
        assert!(solved.controls.iter().any(|c| c.id.0 == 5701));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5707));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5711));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5713));
        Ok(())
    }
}
