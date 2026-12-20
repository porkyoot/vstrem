//! Typed UI event routing for `Face` screens (`screen-06`..`08`).

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, AutoBlinkMode, EmotionPreset, GazeMode, GhostThreshold,
    ThresholdComparator, UnitFloat, VrcftParam, WinkState,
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
        FaceI18nKey::GazeCamera => PageAction::Event(AppEvent::SetGazeMode(GazeMode::Camera)),
        FaceI18nKey::GazeCursor => PageAction::Event(AppEvent::SetGazeMode(GazeMode::Cursor)),
        FaceI18nKey::GazeMicroSaccades => {
            PageAction::Event(AppEvent::SetGazeMode(GazeMode::MicroSaccades))
        }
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

/// Toggles the `≥` / `≤` comparator on a `screen-06` Ghost-Threshold slider (`5608` or `5609`).
pub fn toggle_ghost_comparator(store: &BroadcastStore<AppState>, widget_id: u64) -> PageAction {
    let (preset, fallback) = if widget_id == 5609 {
        (EmotionPreset::Surprised, 0.55)
    } else {
        (EmotionPreset::Happy, 0.50)
    };
    let prev = rule_for(store, preset, fallback);
    PageAction::Event(AppEvent::SetExpressionThreshold {
        preset,
        rule: GhostThreshold {
            comparator: prev.comparator.toggle(),
            ..prev
        },
    })
}

/// Applies an absolute normalized `[0.0, 1.0]` slider drag on `Face` screens (`06`..`08`).
pub fn route_face_slider_set(
    store: &BroadcastStore<AppState>,
    f: FaceI18nKey,
    val: f32,
) -> PageAction {
    let unit = UnitFloat::clamped(val);
    match f {
        FaceI18nKey::RuleJawOpen => {
            let prev = rule_for(store, EmotionPreset::Surprised, 0.55);
            PageAction::Event(AppEvent::SetExpressionThreshold {
                preset: EmotionPreset::Surprised,
                rule: GhostThreshold {
                    threshold: unit,
                    ..prev
                },
            })
        }
        FaceI18nKey::RuleBrowInnerUp | FaceI18nKey::GlobalSensitivity => {
            let prev = rule_for(store, EmotionPreset::Happy, 0.50);
            PageAction::Event(AppEvent::SetExpressionThreshold {
                preset: EmotionPreset::Happy,
                rule: GhostThreshold {
                    threshold: unit,
                    ..prev
                },
            })
        }
        FaceI18nKey::PupilClamp => PageAction::Event(AppEvent::SetVrcftParam {
            param: VrcftParam::EyeDilation,
            value: unit.get(),
        }),
        FaceI18nKey::AttackStiffness => PageAction::Event(AppEvent::SetExpressionSpring {
            stiffness: unit.get().mul_add(540.0, 60.0),
            damping_ratio: store.staged().tracking_tuning.transition_damping,
        }),
        FaceI18nKey::ReleaseDamping => PageAction::Event(AppEvent::SetExpressionSpring {
            stiffness: store.staged().tracking_tuning.transition_stiffness,
            damping_ratio: unit.get().mul_add(1.6, 0.2),
        }),
        _ => PageAction::Unhandled,
    }
}

fn rule_for(
    store: &BroadcastStore<AppState>,
    preset: EmotionPreset,
    fallback: f32,
) -> GhostThreshold {
    store
        .staged()
        .expression_thresholds
        .get(&preset)
        .copied()
        .unwrap_or_else(|| GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(fallback),
            disable_blink_while_active: false,
        })
}

fn scroll_threshold(
    store: &BroadcastStore<AppState>,
    preset: EmotionPreset,
    fallback: f32,
    delta: f32,
) -> PageAction {
    let prev = rule_for(store, preset, fallback);
    PageAction::Event(AppEvent::SetExpressionThreshold {
        preset,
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
        FaceI18nKey::RuleJawOpen => scroll_threshold(store, EmotionPreset::Surprised, 0.55, delta),
        FaceI18nKey::GlobalSensitivity
        | FaceI18nKey::RuleBrowInnerUp
        | FaceI18nKey::DisableBlinkExpr => {
            scroll_threshold(store, EmotionPreset::Happy, 0.50, delta)
        }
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
