//! Slider drag, scroll, and Ghost-Threshold comparator handlers for `Face` screens (`06`..`08`).

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, EmotionPreset, GhostThreshold, ThresholdComparator, UnitFloat, VrcftParam,
};
use vstrem_i18n::FaceI18nKey;

use crate::studio_events_types::{PageAction, apply_store_edit};

pub fn rule_for(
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

const fn toggle_clamp(clamp: &mut GhostThreshold) {
    clamp.comparator = clamp.comparator.toggle();
}

/// Toggles the `≥` / `≤` comparator on a `screen-06` or `screen-07` Ghost-Threshold slider.
pub fn toggle_ghost_comparator(store: &mut BroadcastStore<AppState>, widget_id: u64) -> PageAction {
    match widget_id {
        5711 => {
            return apply_store_edit(store, |st| {
                let clamps = &mut st.tracking_tuning.ocular_clamps;
                toggle_clamp(&mut clamps.blink_left);
            });
        }
        5712 => {
            return apply_store_edit(store, |st| {
                let clamps = &mut st.tracking_tuning.ocular_clamps;
                toggle_clamp(&mut clamps.blink_right);
            });
        }
        5713 => {
            return apply_store_edit(store, |st| {
                let clamps = &mut st.tracking_tuning.ocular_clamps;
                toggle_clamp(&mut clamps.look_up_down);
            });
        }
        _ => {}
    }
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
    store: &mut BroadcastStore<AppState>,
    f: FaceI18nKey,
    val: f32,
) -> PageAction {
    let unit = UnitFloat::clamped(val);
    match f {
        FaceI18nKey::GlobalSensitivity => PageAction::Event(AppEvent::SetTrackingSensitivity(unit)),
        FaceI18nKey::RuleJawOpen => {
            set_threshold_action(store, EmotionPreset::Surprised, 0.55, unit)
        }
        FaceI18nKey::RuleBrowInnerUp => {
            set_threshold_action(store, EmotionPreset::Happy, 0.50, unit)
        }
        FaceI18nKey::PupilClamp => PageAction::Event(AppEvent::SetVrcftParam {
            param: VrcftParam::EyeDilation,
            value: unit.get(),
        }),
        FaceI18nKey::BlinkInterval => {
            apply_store_edit(store, |st| st.expression.blink_interval = unit)
        }
        FaceI18nKey::BlinkSpeed => apply_store_edit(store, |st| st.expression.blink_speed = unit),
        other => route_clamp_or_spring_slider(store, other, unit),
    }
}

fn route_clamp_or_spring_slider(
    store: &mut BroadcastStore<AppState>,
    f: FaceI18nKey,
    unit: UnitFloat,
) -> PageAction {
    match f {
        FaceI18nKey::ClampBlinkLeft => apply_store_edit(store, |st| {
            let clamps = &mut st.tracking_tuning.ocular_clamps;
            clamps.blink_left.threshold = unit;
        }),
        FaceI18nKey::ClampBlinkRight => apply_store_edit(store, |st| {
            let clamps = &mut st.tracking_tuning.ocular_clamps;
            clamps.blink_right.threshold = unit;
        }),
        FaceI18nKey::ClampLookUpDown => apply_store_edit(store, |st| {
            let clamps = &mut st.tracking_tuning.ocular_clamps;
            clamps.look_up_down.threshold = unit;
        }),
        FaceI18nKey::MixerSensitivity => {
            apply_store_edit(store, |st| st.tracking_tuning.mixer_sensitivity = unit)
        }
        FaceI18nKey::AttackStiffness => PageAction::Event(AppEvent::SetExpressionSpring {
            stiffness: unit.get().mul_add(740.0, 60.0),
            damping_ratio: store.staged().tracking_tuning.transition_damping,
        }),
        FaceI18nKey::ReleaseDamping => PageAction::Event(AppEvent::SetExpressionSpring {
            stiffness: store.staged().tracking_tuning.transition_stiffness,
            damping_ratio: unit.get().mul_add(1.6, 0.2),
        }),
        _ => PageAction::Unhandled,
    }
}

fn set_threshold_action(
    store: &BroadcastStore<AppState>,
    preset: EmotionPreset,
    fallback: f32,
    threshold: UnitFloat,
) -> PageAction {
    let prev = rule_for(store, preset, fallback);
    PageAction::Event(AppEvent::SetExpressionThreshold {
        preset,
        rule: GhostThreshold { threshold, ..prev },
    })
}

const fn current_unit_slider_value(staged: &AppState, f: FaceI18nKey) -> Option<f32> {
    let cur = staged.tracking_tuning;
    let clamps = cur.ocular_clamps;
    match f {
        FaceI18nKey::GlobalSensitivity => Some(cur.global_sensitivity.get()),
        FaceI18nKey::PupilClamp => Some(staged.facial.eye_dilation.get()),
        FaceI18nKey::BlinkInterval => Some(staged.expression.blink_interval.get()),
        FaceI18nKey::BlinkSpeed => Some(staged.expression.blink_speed.get()),
        FaceI18nKey::ClampBlinkLeft => Some(clamps.blink_left.threshold.get()),
        FaceI18nKey::ClampBlinkRight => Some(clamps.blink_right.threshold.get()),
        FaceI18nKey::ClampLookUpDown => Some(clamps.look_up_down.threshold.get()),
        FaceI18nKey::MixerSensitivity => Some(cur.mixer_sensitivity.get()),
        _ => None,
    }
}

pub fn route_face_scroll(
    store: &mut BroadcastStore<AppState>,
    f: FaceI18nKey,
    delta: f32,
) -> PageAction {
    if let Some(base) = current_unit_slider_value(store.staged(), f) {
        return route_face_slider_set(store, f, base + delta);
    }
    let cur = store.staged().tracking_tuning;
    match f {
        FaceI18nKey::RuleJawOpen => {
            let prev = rule_for(store, EmotionPreset::Surprised, 0.55);
            let next = UnitFloat::clamped(prev.threshold.get() + delta);
            set_threshold_action(store, EmotionPreset::Surprised, 0.55, next)
        }
        FaceI18nKey::RuleBrowInnerUp | FaceI18nKey::DisableBlinkExpr => {
            let prev = rule_for(store, EmotionPreset::Happy, 0.50);
            let next = UnitFloat::clamped(prev.threshold.get() + delta);
            set_threshold_action(store, EmotionPreset::Happy, 0.50, next)
        }
        FaceI18nKey::AttackStiffness => PageAction::Event(AppEvent::SetExpressionSpring {
            stiffness: delta.mul_add(740.0, cur.transition_stiffness),
            damping_ratio: cur.transition_damping,
        }),
        FaceI18nKey::ReleaseDamping => PageAction::Event(AppEvent::SetExpressionSpring {
            stiffness: cur.transition_stiffness,
            damping_ratio: delta.mul_add(1.6, cur.transition_damping),
        }),
        _ => PageAction::Unhandled,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppEvent, AppState, ThresholdComparator};
    use vstrem_i18n::FaceI18nKey;

    use super::{PageAction, route_face_scroll, route_face_slider_set, toggle_ghost_comparator};

    #[test]
    fn updates_face_sliders_scroll_and_ocular_comparators() {
        let mut store = BroadcastStore::new(AppState::default());
        drop(toggle_ghost_comparator(&mut store, 5711));
        assert_eq!(
            store
                .live()
                .tracking_tuning
                .ocular_clamps
                .blink_left
                .comparator,
            ThresholdComparator::GreaterOrEqual
        );
        drop(route_face_slider_set(
            &mut store,
            FaceI18nKey::BlinkInterval,
            0.4,
        ));
        assert!((store.live().expression.blink_interval.get() - 0.4).abs() < 1e-5);
        assert!(matches!(
            route_face_scroll(&mut store, FaceI18nKey::RuleBrowInnerUp, 0.1),
            PageAction::Event(AppEvent::SetExpressionThreshold { .. })
        ));
        assert!(matches!(
            route_face_slider_set(&mut store, FaceI18nKey::GlobalSensitivity, 0.8),
            PageAction::Event(AppEvent::SetTrackingSensitivity(v)) if (v.get() - 0.8).abs() < 1e-5
        ));
        assert!(matches!(
            route_face_scroll(&mut store, FaceI18nKey::GlobalSensitivity, 0.1),
            PageAction::Event(AppEvent::SetTrackingSensitivity(v)) if (v.get() - 0.6).abs() < 1e-5
        ));
    }
}
