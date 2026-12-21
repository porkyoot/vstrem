//! Integration tests proving `screen-03` Kalman smoothing (`5310`) and `screen-06` Global Sensitivity (`5602`)
//! drive `vstrem-core` motion/blendshape projection and reflect faithfully in rebuilt `LayoutNode` trees.

use glam::Quat;
use vstrem::studio_events::dispatch_studio_ui_events;
use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_core::{
    BroadcastStore, dispatch_event,
    facial::{resolve_effective_blendshapes_for_state, resolve_vrm_presets_for_state},
    reduce,
};
use vstrem_domain::{
    AppEvent, AppState, ArkitBlendshape, AvatarSubView, DeltaTime, DomainError, EmotionPreset,
    FaceSubView, StagingAction, StudioRoute, UnitFloat,
};
use vstrem_i18n::{FaceI18nKey, I18nKey, PageI18nKey};
use vstrem_ui_layout::{
    LayoutNode, SliderKind, WidgetId, pages::build_screen_06_face_camera_thresholds,
    templates::StudioViewProps,
};

fn read_slider(root: &LayoutNode, id: u64) -> Option<f32> {
    match root {
        LayoutNode::Slider(s) if s.id.0 == id => match s.kind {
            SliderKind::VrStepperHorizontal { value } | SliderKind::VrStepperVertical { value } => {
                Some(value.get())
            }
            SliderKind::GhostThresholdComparator { rule, .. } => Some(rule.threshold.get()),
            SliderKind::DiscreteNotchedIcon { .. } => None,
        },
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| read_slider(c, id))
        }
        LayoutNode::TonalInspectorCard(c) => c.children.iter().find_map(|ch| read_slider(ch, id)),
        _ => None,
    }
}

fn peak_oscillation_angle(kalman_slider: f32) -> Result<f32, DomainError> {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::Avatar(AvatarSubView::OscKalman));
    drop(dispatch_studio_ui_events(
        &mut store,
        &[UiInteractionEvent::SliderDragged(
            WidgetId(5310),
            I18nKey::Page(PageI18nKey::KalmanSmoothingTitle),
            kalman_slider,
        )],
    ));
    drop(store.apply_staging(StagingAction::CommitToLive));
    let mut state = store.live().clone();
    assert!((state.tracking_tuning.kalman_smoothing.get() - kalman_slider).abs() < 1e-4);

    let dt = DeltaTime::new(1.0 / 60.0)?;
    let mut peak = 0.0_f32;
    for step in 0..30_u32 {
        let sign = if step % 2 == 0 { 1.0 } else { -1.0 };
        let target = Quat::from_rotation_y(sign * 0.40);
        (state, _) = reduce(&state, AppEvent::SetHeadRotation(target));
        (state, _) = reduce(&state, AppEvent::Tick(dt));
        peak = peak.max(state.motion.head_rotation.angle_between(Quat::IDENTITY));
    }
    Ok(peak)
}

#[test]
fn screen_03_kalman_slider_5310_strongly_damps_high_freq_head_oscillations()
-> Result<(), DomainError> {
    let peak_low = peak_oscillation_angle(0.05)?;
    let peak_high = peak_oscillation_angle(0.95)?;
    assert!(peak_low > 0.15);
    assert!(peak_high < peak_low * 0.35);
    Ok(())
}

fn assert_sensitivity_projection(
    store: &mut BroadcastStore<AppState>,
    slider: f32,
    expected_jaw: f32,
) {
    drop(dispatch_studio_ui_events(
        store,
        &[UiInteractionEvent::SliderDragged(
            WidgetId(5602),
            I18nKey::Face(FaceI18nKey::GlobalSensitivity),
            slider,
        )],
    ));
    assert!((store.staged().tracking_tuning.global_sensitivity.get() - slider).abs() < 1e-4);
    assert!(
        !store
            .staged()
            .expression_thresholds
            .contains_key(&EmotionPreset::Happy)
    );

    let props = StudioViewProps::from_app_state(
        store.live(),
        store.staged(),
        store.shell(),
        store.staged_diff_count(),
    );
    let tree = build_screen_06_face_camera_thresholds(&props, None);
    assert_eq!(
        read_slider(&tree, 5602).map(|v| (v - slider).abs() < 1e-4),
        Some(true)
    );

    let mut projected = store.live().clone();
    projected.tracking_tuning.global_sensitivity =
        store.staged().tracking_tuning.global_sensitivity;
    let eff = resolve_effective_blendshapes_for_state(&projected);
    assert!((eff.get(ArkitBlendshape::JawOpen).get() - expected_jaw).abs() < 1e-4);
    assert!((resolve_vrm_presets_for_state(&projected).aa - expected_jaw).abs() < 1e-4);
}

#[test]
fn screen_06_sensitivity_slider_5602_scales_mouth_and_reflects_in_layout_tree() {
    let mut store = BroadcastStore::new(AppState::default());
    drop(dispatch_event(
        &mut store,
        AppEvent::SetBlendshape {
            shape: ArkitBlendshape::JawOpen,
            weight: UnitFloat::clamped(0.40),
        },
    ));
    store.navigate(StudioRoute::Face(FaceSubView::CameraThresholds));

    assert_sensitivity_projection(&mut store, 0.0, 0.16);
    assert_sensitivity_projection(&mut store, 0.50, 0.40);
    assert_sensitivity_projection(&mut store, 1.0, 0.80);

    drop(dispatch_studio_ui_events(
        &mut store,
        &[UiInteractionEvent::Scrolled(
            WidgetId(5602),
            I18nKey::Face(FaceI18nKey::GlobalSensitivity),
            -0.25,
        )],
    ));
    assert!((store.staged().tracking_tuning.global_sensitivity.get() - 0.75).abs() < 1e-4);
    assert!(
        !store
            .staged()
            .expression_thresholds
            .contains_key(&EmotionPreset::Happy)
    );
}
