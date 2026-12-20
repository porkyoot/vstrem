//! Declarative composition for Destination 3 — `Face` (`screen-06-face-camera-thresholds`).

use vstrem_domain::{EmotionPreset, FaceSubView, StudioRoute};
use vstrem_i18n::{FaceI18nKey, I18nKey};

use crate::molecules::{ExpressionDetectEditTile, SegmentedItem};
use crate::organisms::StageOverlayMode;
use crate::roles::{
    DecoratorButtonVariant, IconGlyph, InteractionState, SegmentedGroupKind, SegmentedSeparator,
    SurfaceRole, WidgetId,
};
use crate::templates::{
    self as w, BtnSpec, ShellPageSpec, StageOverlaySlots, StudioViewProps, build_shell_layout,
    ghost_slider, grid_2x2, seg_item, subnav_group,
};
use crate::tree::LayoutNode;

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

fn expr_grid(props: &StudioViewProps) -> LayoutNode {
    let tr = &props.tracking;
    grid_2x2(
        5603,
        [5614, 5615],
        SurfaceRole::InspectorCard,
        [
            LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
                id: WidgetId(5604),
                label: fkey(FaceI18nKey::ExprJoy),
                live_intensity: tr.brow_inner_up_live,
                live_detected: tr.brow_rule.is_triggered(tr.brow_inner_up_live),
                is_edit_target: tr.selected_emotion == EmotionPreset::Happy,
            }),
            LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
                id: WidgetId(5605),
                label: fkey(FaceI18nKey::ExprSurprised),
                live_intensity: tr.jaw_open_live,
                live_detected: tr.jaw_rule.is_triggered(tr.jaw_open_live),
                is_edit_target: tr.selected_emotion == EmotionPreset::Surprised,
            }),
            LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
                id: WidgetId(5606),
                label: fkey(FaceI18nKey::ExprAngry),
                live_intensity: tr.angry_live,
                live_detected: tr.angry_rule.is_triggered(tr.angry_live),
                is_edit_target: tr.selected_emotion == EmotionPreset::Angry,
            }),
            LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
                id: WidgetId(5607),
                label: fkey(FaceI18nKey::ExprSmirk),
                live_intensity: tr.smirk_live,
                live_detected: tr.smirk_rule.is_triggered(tr.smirk_live),
                is_edit_target: tr.selected_emotion == EmotionPreset::Relaxed,
            }),
        ],
    )
}

fn screen_06_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let calibrate = w::dec_btn(
        BtnSpec {
            id: 5601,
            label: fkey(FaceI18nKey::CalibrateNeutral),
            icon: IconGlyph::Camera,
            variant: DecoratorButtonVariant::PrimaryFilled,
        },
        state,
    );
    let tr = &props.tracking;
    vec![
        calibrate,
        w::slider_h(
            5602,
            fkey(FaceI18nKey::GlobalSensitivity),
            tr.global_sensitivity,
            state,
        ),
        expr_grid(props),
        ghost_slider(
            5608,
            fkey(FaceI18nKey::RuleBrowInnerUp),
            tr.brow_inner_up_live,
            tr.brow_rule,
        ),
        ghost_slider(
            5609,
            fkey(FaceI18nKey::RuleJawOpen),
            tr.jaw_open_live,
            tr.jaw_rule,
        ),
        w::switch_atom(
            5610,
            fkey(FaceI18nKey::DisableBlinkExpr),
            tr.jaw_rule.disable_blink_while_active,
            state,
        ),
    ]
}

/// Declaratively composes `screen-06-face-camera-thresholds` inside `ShellLayout`.
#[must_use]
pub fn build_screen_06_face_camera_thresholds(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let cam_source = w::seg_group(
        5611,
        SegmentedGroupKind::CustomChip(SegmentedSeparator::SplitCut),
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
        props.tracking.camera_source.index(),
    );
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Face(FaceSubView::CameraThresholds),
            inspector_title: fkey(FaceI18nKey::TabCameraThresholds),
            inspector_children: screen_06_inspector(props, state),
            stage_overlay: StageOverlayMode::FaceCameraMesh,
            overlays: StageOverlaySlots {
                top_left: Some(face_subnav(FaceSubView::CameraThresholds, state)),
                top_right: Some(cam_source),
                right_center: None,
                bottom_center: None,
            },
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_domain::FaceSubView;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_screen_06_face_camera_thresholds, face_subnav, screen_06_inspector};
    use crate::{
        molecules::SliderKind, roles::InteractionState, taffy_solve::solve_layout,
        templates::StudioViewProps, tree::LayoutNode,
    };

    fn has_seg_selected(node: &LayoutNode, id: u64, idx: usize) -> bool {
        match node {
            LayoutNode::SegmentedGroup(g) if g.id.0 == id => g.selected_index == idx,
            LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
                children.iter().any(|c| has_seg_selected(c, id, idx))
            }
            LayoutNode::TonalInspectorCard(c) => {
                c.children.iter().any(|ch| has_seg_selected(ch, id, idx))
            }
            _ => false,
        }
    }

    fn has_detected_tile(node: &LayoutNode, id: u64) -> bool {
        match node {
            LayoutNode::ExpressionDetectEditTile(t) if t.id.0 == id => t.live_detected,
            LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
                children.iter().any(|c| has_detected_tile(c, id))
            }
            LayoutNode::TonalInspectorCard(c) => {
                c.children.iter().any(|ch| has_detected_tile(ch, id))
            }
            _ => false,
        }
    }

    #[test]
    fn screen_06_camera_thresholds_binds_expr_tiles_and_ghost_sliders()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut fix = StudioViewProps::default_with_tokens(&p, &d);
        fix.tracking.camera_source = vstrem_domain::FaceCameraSource::Vmc;
        let tree = build_screen_06_face_camera_thresholds(&fix, None);
        let solved = solve_layout(&tree, &d, 1600, 1000)?;
        assert!(solved.controls.iter().any(|c| c.id.0 == 5605));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5608));
        assert!(solved.controls.iter().any(|c| c.id.0 == 5611));
        assert!(has_seg_selected(&tree, 5611, 1));
        let mut wave_props = fix.clone();
        wave_props.tracking.brow_inner_up_live = vstrem_domain::UnitFloat::ONE;
        let wave_insp = screen_06_inspector(&wave_props, InteractionState::Resting);
        assert!(has_detected_tile(&wave_insp[2], 5604));
        let insp = screen_06_inspector(&fix, InteractionState::Resting);
        assert!(matches!(
            &insp[4],
            LayoutNode::Slider(s)
                if matches!(s.kind, SliderKind::GhostThresholdComparator { rule, .. } if (rule.threshold.get() - 0.55).abs() < 1e-5)
        ));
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
