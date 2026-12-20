//! Lot 6 TDD verification of Face tracking screens (`06`..`08`) and FPS cap pacing intervals.

use vstrem::{runtime::frame_interval_for_fps_cap, studio_events::dispatch_studio_ui_events};
use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppState, ExpressionBlendMode, FaceCameraSource, FaceSubView, StudioRoute, ThresholdComparator,
};
use vstrem_i18n::{FaceI18nKey, I18nKey};
use vstrem_ui_layout::WidgetId;

#[test]
fn screen_06_routes_camera_source_and_sensitivity() {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::Face(FaceSubView::CameraThresholds));
    drop(dispatch_studio_ui_events(
        &mut store,
        &[
            UiInteractionEvent::SliderDragged(
                WidgetId(5602),
                I18nKey::Face(FaceI18nKey::GlobalSensitivity),
                0.31,
            ),
            UiInteractionEvent::Clicked(
                WidgetId(5613),
                I18nKey::Face(FaceI18nKey::CameraSourceVmc),
            ),
        ],
    ));
    assert!((store.staged().tracking_tuning.global_sensitivity.get() - 0.31).abs() < 1e-4);
    assert_eq!(
        store.staged().tracking_tuning.camera_source,
        FaceCameraSource::Vmc
    );
}

#[test]
fn screen_07_routes_blink_and_ocular_clamps() {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::Face(FaceSubView::EyesBlink));
    drop(dispatch_studio_ui_events(
        &mut store,
        &[
            UiInteractionEvent::SliderDragged(
                WidgetId(5709),
                I18nKey::Face(FaceI18nKey::BlinkInterval),
                0.18,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5710),
                I18nKey::Face(FaceI18nKey::BlinkSpeed),
                0.87,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5711),
                I18nKey::Face(FaceI18nKey::ClampBlinkLeft),
                0.61,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5712),
                I18nKey::Face(FaceI18nKey::ClampBlinkRight),
                0.62,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5713),
                I18nKey::Face(FaceI18nKey::ClampLookUpDown),
                0.63,
            ),
            UiInteractionEvent::Clicked(WidgetId(5712), I18nKey::ComparatorGreaterEqual),
        ],
    ));
    assert!((store.staged().expression.blink_interval.get() - 0.18).abs() < 1e-4);
    assert!((store.staged().expression.blink_speed.get() - 0.87).abs() < 1e-4);
    let clamps = store.staged().tracking_tuning.ocular_clamps;
    assert!((clamps.blink_left.threshold.get() - 0.61).abs() < 1e-4);
    assert!((clamps.blink_right.threshold.get() - 0.62).abs() < 1e-4);
    assert!((clamps.look_up_down.threshold.get() - 0.63).abs() < 1e-4);
    assert_eq!(
        clamps.blink_right.comparator,
        ThresholdComparator::GreaterOrEqual
    );
    assert_eq!(
        clamps.blink_left.comparator,
        ThresholdComparator::LessOrEqual
    );
}

#[test]
fn screen_08_spring_bounds_and_fps_cap_intervals_route_independently() {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::Face(FaceSubView::TransitionsSpring));
    drop(dispatch_studio_ui_events(
        &mut store,
        &[
            UiInteractionEvent::Clicked(WidgetId(5809), I18nKey::Face(FaceI18nKey::BlendExclusive)),
            UiInteractionEvent::SliderDragged(
                WidgetId(5810),
                I18nKey::Face(FaceI18nKey::MixerSensitivity),
                0.55,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5812),
                I18nKey::Face(FaceI18nKey::AttackStiffness),
                1.0,
            ),
            UiInteractionEvent::SliderDragged(
                WidgetId(5813),
                I18nKey::Face(FaceI18nKey::ReleaseDamping),
                1.0,
            ),
        ],
    ));
    assert_eq!(
        store.staged().tracking_tuning.blend_mode,
        ExpressionBlendMode::Exclusive
    );
    assert!((store.staged().tracking_tuning.mixer_sensitivity.get() - 0.55).abs() < 1e-4);
    assert!((store.staged().tracking_tuning.transition_stiffness - 800.0).abs() < 1e-3);
    assert!((store.staged().tracking_tuning.transition_damping - 1.8).abs() < 1e-3);

    assert_eq!(frame_interval_for_fps_cap(60).as_millis(), 16);
    assert_eq!(frame_interval_for_fps_cap(90).as_millis(), 11);
    assert_eq!(frame_interval_for_fps_cap(120).as_millis(), 8);
}
