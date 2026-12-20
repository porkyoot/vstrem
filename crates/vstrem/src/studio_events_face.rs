//! Typed UI click event routing for `Face` screens (`screen-06`..`08`).

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, AutoBlinkMode, EmotionPreset, ExpressionBlendMode, FaceCameraSource,
    GazeMode, GhostThreshold, UnitFloat, WinkState,
};
use vstrem_i18n::FaceI18nKey;

use crate::studio_events_face_sliders::rule_for;
pub use crate::studio_events_face_sliders::{
    route_face_scroll, route_face_slider_set, toggle_ghost_comparator,
};
use crate::studio_events_types::{PageAction, apply_store_edit};

const FACE_EMOTIONS: [(FaceI18nKey, EmotionPreset); 4] = [
    (FaceI18nKey::ExprJoy, EmotionPreset::Happy),
    (FaceI18nKey::ExprSurprised, EmotionPreset::Surprised),
    (FaceI18nKey::ExprAngry, EmotionPreset::Angry),
    (FaceI18nKey::ExprSmirk, EmotionPreset::Relaxed),
];

const FACE_CAM_SOURCES: [(FaceI18nKey, FaceCameraSource); 2] = [
    (FaceI18nKey::CameraSourceWebcam, FaceCameraSource::Webcam),
    (FaceI18nKey::CameraSourceVmc, FaceCameraSource::Vmc),
];

const FACE_GAZE_MODES: [(FaceI18nKey, GazeMode); 3] = [
    (FaceI18nKey::GazeCamera, GazeMode::Camera),
    (FaceI18nKey::GazeCursor, GazeMode::Cursor),
    (FaceI18nKey::GazeMicroSaccades, GazeMode::MicroSaccades),
];

const FACE_BLEND_MODES: [(FaceI18nKey, ExpressionBlendMode); 3] = [
    (FaceI18nKey::BlendAdditive, ExpressionBlendMode::Additive),
    (
        FaceI18nKey::BlendMultiplicative,
        ExpressionBlendMode::Multiplicative,
    ),
    (FaceI18nKey::BlendExclusive, ExpressionBlendMode::Exclusive),
];

pub fn route_face_click(store: &mut BroadcastStore<AppState>, f: FaceI18nKey) -> PageAction {
    if let Some((_, preset)) = FACE_EMOTIONS.iter().find(|(k, _)| *k == f) {
        let p = *preset;
        drop(apply_store_edit(store, |st| {
            st.tracking_tuning.selected_emotion = p;
        }));
        return PageAction::Event(AppEvent::SetEmotion {
            preset: p,
            weight: UnitFloat::ONE,
        });
    }
    if let Some((_, src)) = FACE_CAM_SOURCES.iter().find(|(k, _)| *k == f) {
        return apply_store_edit(store, |st| st.tracking_tuning.camera_source = *src);
    }
    if let Some((_, gaze)) = FACE_GAZE_MODES.iter().find(|(k, _)| *k == f) {
        return PageAction::Event(AppEvent::SetGazeMode(*gaze));
    }
    if let Some((_, mode)) = FACE_BLEND_MODES.iter().find(|(k, _)| *k == f) {
        return apply_store_edit(store, |st| st.tracking_tuning.blend_mode = *mode);
    }
    route_face_toggle_click(store, f)
}

fn route_face_toggle_click(store: &BroadcastStore<AppState>, f: FaceI18nKey) -> PageAction {
    match f {
        FaceI18nKey::CalibrateNeutral => PageAction::Event(AppEvent::RecalibratePose),
        FaceI18nKey::AutoNaturalBlink => toggle_auto_blink(store),
        FaceI18nKey::IndependentWinkLock => cycle_wink(store),
        FaceI18nKey::DisableBlinkExpr => {
            let prev = rule_for(store, EmotionPreset::Surprised, 0.55);
            PageAction::Event(AppEvent::SetExpressionThreshold {
                preset: EmotionPreset::Surprised,
                rule: GhostThreshold {
                    disable_blink_while_active: !prev.disable_blink_while_active,
                    ..prev
                },
            })
        }
        FaceI18nKey::TestTransitionLoop => PageAction::Event(AppEvent::ToggleTransitionLoop),
        _ => PageAction::Unhandled,
    }
}

const fn toggle_auto_blink(store: &BroadcastStore<AppState>) -> PageAction {
    let next = match store.staged().expression.auto_blink {
        AutoBlinkMode::Disabled => AutoBlinkMode::Enabled,
        AutoBlinkMode::Enabled => AutoBlinkMode::Disabled,
    };
    PageAction::Event(AppEvent::SetAutoBlink(next))
}

const fn cycle_wink(store: &BroadcastStore<AppState>) -> PageAction {
    let next = match store.staged().expression.wink {
        WinkState::None => WinkState::Left,
        WinkState::Left => WinkState::Right,
        WinkState::Right => WinkState::None,
    };
    PageAction::Event(AppEvent::SetWink(next))
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppEvent, AppState, EmotionPreset, FaceCameraSource};
    use vstrem_i18n::FaceI18nKey;

    use super::{PageAction, route_face_click};

    #[test]
    fn routes_face_presets_and_source_toggles() {
        let mut store = BroadcastStore::new(AppState::default());
        assert!(matches!(
            route_face_click(&mut store, FaceI18nKey::ExprJoy),
            PageAction::Event(AppEvent::SetEmotion {
                preset: EmotionPreset::Happy,
                ..
            })
        ));
        drop(route_face_click(&mut store, FaceI18nKey::CameraSourceVmc));
        assert_eq!(
            store.live().tracking_tuning.camera_source,
            FaceCameraSource::Vmc
        );
    }
}
