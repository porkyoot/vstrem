//! Typed UI event routing for `Face` screens (`screen-06`..`08`).

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, AutoBlinkMode, EmotionPreset, GhostThreshold, ThresholdComparator,
    TrackingProfile, UnitFloat, WinkState,
};
use vstrem_i18n::FaceI18nKey;

use crate::studio_events_types::PageAction;

const FACE_EMOTIONS: [(FaceI18nKey, EmotionPreset); 4] = [
    (FaceI18nKey::ExprJoy, EmotionPreset::Happy),
    (FaceI18nKey::ExprSurprised, EmotionPreset::Surprised),
    (FaceI18nKey::ExprAngry, EmotionPreset::Angry),
    (FaceI18nKey::ExprSmirk, EmotionPreset::Relaxed),
];

pub fn route_face_click(store: &BroadcastStore<AppState>, f: FaceI18nKey) -> PageAction {
    if let Some((_, preset)) = FACE_EMOTIONS.iter().find(|(k, _)| *k == f) {
        return emotion_action(*preset);
    }
    match f {
        FaceI18nKey::CalibrateNeutral => PageAction::Event(AppEvent::RecalibratePose),
        FaceI18nKey::AutoNaturalBlink => toggle_auto_blink(store),
        FaceI18nKey::IndependentWinkLock => cycle_wink(store),
        FaceI18nKey::GazeMicroSaccades => PageAction::Event(AppEvent::SetTrackingSaccades(
            !store.staged().facial.saccades_enabled,
        )),
        FaceI18nKey::GazeCamera => {
            PageAction::Event(AppEvent::SetTrackingProfile(TrackingProfile::Lifelike))
        }
        FaceI18nKey::GazeCursor => {
            PageAction::Event(AppEvent::SetTrackingProfile(TrackingProfile::Cinematic))
        }
        _ => PageAction::Unhandled,
    }
}

fn scroll_threshold(store: &BroadcastStore<AppState>, delta: f32) -> PageAction {
    let prev = store
        .staged()
        .expression_thresholds
        .get(&EmotionPreset::Happy)
        .copied()
        .unwrap_or(GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(0.5),
            disable_blink_while_active: false,
        });
    PageAction::Event(AppEvent::SetExpressionThreshold {
        preset: EmotionPreset::Happy,
        rule: GhostThreshold {
            threshold: UnitFloat::clamped(prev.threshold.get() + delta),
            ..prev
        },
    })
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

const fn emotion_action(preset: EmotionPreset) -> PageAction {
    PageAction::Event(AppEvent::SetEmotion {
        preset,
        weight: UnitFloat::ONE,
    })
}

pub fn route_face_scroll(
    store: &BroadcastStore<AppState>,
    f: FaceI18nKey,
    delta: f32,
) -> PageAction {
    match f {
        FaceI18nKey::GlobalSensitivity
        | FaceI18nKey::RuleBrowInnerUp
        | FaceI18nKey::RuleJawOpen
        | FaceI18nKey::DisableBlinkExpr => scroll_threshold(store, delta),
        FaceI18nKey::BlinkInterval
        | FaceI18nKey::BlinkSpeed
        | FaceI18nKey::ClampBlinkLeft
        | FaceI18nKey::ClampBlinkRight
        | FaceI18nKey::ClampLookUpDown
        | FaceI18nKey::PupilClamp => {
            let facial = store.staged().facial;
            let prev = facial.eyelid_coupling.get();
            PageAction::Event(AppEvent::SetEyelidCoupling(UnitFloat::clamped(
                prev + delta,
            )))
        }
        FaceI18nKey::AttackStiffness
        | FaceI18nKey::ReleaseDamping
        | FaceI18nKey::MixerSensitivity => {
            let expr = &store.staged().expression;
            let prev = expr.current_emotion_weight.get();
            PageAction::Event(AppEvent::SetEmotion {
                preset: expr.emotion,
                weight: UnitFloat::clamped(prev + delta),
            })
        }
        _ => PageAction::Unhandled,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppEvent, AppState, EmotionPreset};
    use vstrem_i18n::FaceI18nKey;

    use super::{PageAction, route_face_click, route_face_scroll};

    #[test]
    fn routes_face_presets_and_threshold_scroll() {
        let store = BroadcastStore::new(AppState::default());
        assert!(matches!(
            route_face_click(&store, FaceI18nKey::ExprJoy),
            PageAction::Event(AppEvent::SetEmotion {
                preset: EmotionPreset::Happy,
                ..
            })
        ));
        assert!(matches!(
            route_face_scroll(&store, FaceI18nKey::GlobalSensitivity, 0.1),
            PageAction::Event(AppEvent::SetExpressionThreshold { .. })
        ));
    }
}
