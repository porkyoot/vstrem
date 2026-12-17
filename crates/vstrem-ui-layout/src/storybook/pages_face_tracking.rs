//! Declarative composition for Destination 3 — `Face` (`screen-06-face-camera-thresholds`).

use vstrem_domain::{FaceSubView, GhostThreshold, UnitFloat};
use vstrem_i18n::{FaceI18nKey, I18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_batch_b_helpers::{ghost_slider, seg_item, subnav_group};
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{self as w, BtnSpec};
use crate::{
    molecules::{ExpressionDetectEditTile, SegmentedItem},
    organisms::StageOverlayMode,
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState, WidgetId},
    tree::LayoutNode,
};

const fn fkey(k: FaceI18nKey) -> I18nKey {
    I18nKey::Face(k)
}

const FACE_TABS: &[SegmentedItem] = &[
    seg_item(
        5031,
        fkey(FaceI18nKey::TabCameraThresholds),
        IconGlyph::Camera,
    ),
    seg_item(5032, fkey(FaceI18nKey::TabEyesBlink), IconGlyph::Face),
    seg_item(
        5033,
        fkey(FaceI18nKey::TabTransitionsSpring),
        IconGlyph::Play,
    ),
];

/// Shared 3-segment `ExclusiveConnectedButtonGroup` sub-navigation for Destination 3 (`Face`).
#[must_use]
pub fn face_subnav(active: FaceSubView, state: InteractionState) -> LayoutNode {
    let idx = match active {
        FaceSubView::CameraThresholds => 0,
        FaceSubView::EyesBlink => 1,
        FaceSubView::TransitionsSpring => 2,
    };
    subnav_group(5030, FACE_TABS, idx, state)
}

fn expr_grid(fixture: &StoryFixtureState) -> LayoutNode {
    w::inspector_row(
        5603,
        8.0,
        vec![
            LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
                id: WidgetId(5604),
                label: fkey(FaceI18nKey::ExprJoy),
                live_intensity: fixture.live_wave_value,
                live_detected: fixture.live_detected,
                is_edit_target: false,
            }),
            LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
                id: WidgetId(5605),
                label: fkey(FaceI18nKey::ExprSurprised),
                live_intensity: fixture.slider_value,
                live_detected: true,
                is_edit_target: true,
            }),
            LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
                id: WidgetId(5606),
                label: fkey(FaceI18nKey::ExprAngry),
                live_intensity: UnitFloat::clamped(0.14),
                live_detected: false,
                is_edit_target: false,
            }),
            LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
                id: WidgetId(5607),
                label: fkey(FaceI18nKey::ExprSmirk),
                live_intensity: UnitFloat::clamped(0.32),
                live_detected: false,
                is_edit_target: false,
            }),
        ],
    )
}

fn screen_06_inspector(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    let calibrate = w::dec_btn(
        BtnSpec {
            id: 5601,
            label: fkey(FaceI18nKey::CalibrateNeutral),
            icon: IconGlyph::Camera,
            variant: DecoratorButtonVariant::PrimaryFilled,
        },
        state,
    );
    let jaw_rule = GhostThreshold {
        threshold: UnitFloat::clamped(0.55),
        ..fixture.threshold_rule
    };
    vec![
        calibrate,
        w::slider_h(
            5602,
            fkey(FaceI18nKey::GlobalSensitivity),
            fixture.slider_value,
            state,
        ),
        expr_grid(fixture),
        ghost_slider(
            5608,
            fkey(FaceI18nKey::RuleBrowInnerUp),
            fixture.live_wave_value,
            fixture.threshold_rule,
        ),
        ghost_slider(
            5609,
            fkey(FaceI18nKey::RuleJawOpen),
            UnitFloat::clamped(0.18),
            jaw_rule,
        ),
        w::switch_atom(
            5610,
            fkey(FaceI18nKey::DisableBlinkExpr),
            fixture.threshold_rule.disable_blink_while_active,
            state,
        ),
    ]
}

/// Declaratively composes `screen-06-face-camera-thresholds` inside `ShellLayout`.
#[must_use]
pub fn build_screen_06_face_camera_thresholds(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let cam_source = w::seg_group(
        5611,
        crate::roles::SegmentedGroupKind::CustomChip(crate::roles::SegmentedSeparator::SplitCut),
        vec![
            SegmentedItem {
                id: WidgetId(5612),
                label: fkey(FaceI18nKey::CameraSourceWebcam),
                icon: IconGlyph::Camera,
            },
            SegmentedItem {
                id: WidgetId(5613),
                label: fkey(FaceI18nKey::CameraSourceVmc),
                icon: IconGlyph::Face,
            },
        ],
        fixture.selected_segment % 2,
    );
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: vstrem_domain::StudioRoute::Face(FaceSubView::CameraThresholds),
            inspector_title: fkey(FaceI18nKey::TabCameraThresholds),
            inspector_children: screen_06_inspector(fixture, state),
            top_tabs: Some(face_subnav(FaceSubView::CameraThresholds, state)),
            stage_overlay: StageOverlayMode::FaceCameraMesh,
            stage_pods: vec![cam_source],
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_domain::FaceSubView;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_screen_06_face_camera_thresholds, face_subnav, screen_06_inspector};
    use crate::{
        molecules::SliderKind,
        roles::InteractionState,
        storybook::fixtures::{StoryFixtureState, StoryPreset},
        taffy_solve::solve_layout,
        tree::LayoutNode,
    };

    #[test]
    fn screen_06_camera_thresholds_binds_expr_tiles_and_ghost_sliders()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut fix = StoryFixtureState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);
        fix.selected_segment = 4;
        let tree = build_screen_06_face_camera_thresholds(&fix, None);
        let solved = solve_layout(&tree, &d, 1440, 900)?;
        assert!(solved.controls.iter().any(|c| c.id.0 == 5605));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5608));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5611));
        let insp = screen_06_inspector(&fix, InteractionState::Resting);
        assert!(matches!(
            &insp[4],
            LayoutNode::Slider(s)
                if matches!(s.kind, SliderKind::GhostThresholdComparator { rule, .. } if (rule.threshold.get() - 0.55).abs() < 1e-5)
        ));
        if let LayoutNode::Box { children, .. } = &tree
            && let Some(LayoutNode::Box { children: ws, .. }) = children.get(2)
            && let Some(LayoutNode::Box { children: pods, .. }) = ws.get(2)
        {
            assert!(matches!(
                &pods[0],
                LayoutNode::SegmentedGroup(g) if g.selected_index == 0
            ));
        }
        assert!(matches!(
            face_subnav(FaceSubView::EyesBlink, InteractionState::Resting),
            LayoutNode::SegmentedGroup(g) if g.selected_index == 1
        ));
        assert!(matches!(
            face_subnav(FaceSubView::TransitionsSpring, InteractionState::Resting),
            LayoutNode::SegmentedGroup(g) if g.selected_index == 2
        ));
        Ok(())
    }
}
