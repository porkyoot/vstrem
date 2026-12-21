//! Pure effective 52-blendshape projection from `tracked_blendshapes`, emotions, blinks, and ocular coupling.

use std::collections::BTreeMap;

use vstrem_domain::{
    AppState, ArkitBlendshape, BlendshapeArray, EmotionPreset, ExpressionState, GhostThreshold,
    TrackingProfile, UnifiedFacialState, UnitFloat, WinkState,
};

use crate::expression::current_auto_blink_weight;

const DUCHENNE_RATIO: f32 = 0.45;
const GAZE_UP_WIDE_RATIO: f32 = 0.5;
const DEFAULT_SENSITIVITY: UnitFloat = UnitFloat::clamped(0.50);

/// Maps `global_sensitivity` in `[0.0, 1.0]` to a blendshape gain multiplier in `[0.4, 2.0]`
/// with exact identity `0.50 -> 1.0`.
#[must_use]
pub fn tracking_sensitivity_multiplier(sensitivity: UnitFloat) -> f32 {
    let s = sensitivity.get();
    if s <= 0.5 {
        s.mul_add(1.2, 0.4)
    } else {
        (s - 0.5).mul_add(2.0, 1.0)
    }
}

/// Pure projection composing `tracked_blendshapes`, `auto_blink`, `wink`,
/// `current_emotion_weight`, Duchenne coupling, and palpebral coupling without mutating `expr`.
#[must_use]
pub fn resolve_effective_blendshapes(
    expr: &ExpressionState,
    facial: &UnifiedFacialState,
) -> BlendshapeArray {
    resolve_effective_blendshapes_with_sensitivity(expr, facial, DEFAULT_SENSITIVITY)
}

/// Pure projection applying `global_sensitivity` scaling to `tracked_blendshapes` without mutating `expr`.
#[must_use]
pub fn resolve_effective_blendshapes_with_sensitivity(
    expr: &ExpressionState,
    facial: &UnifiedFacialState,
    sensitivity: UnitFloat,
) -> BlendshapeArray {
    let scaled = expr
        .tracked_blendshapes
        .scaled(tracking_sensitivity_multiplier(sensitivity));
    project_from_base(scaled, expr, facial)
}

fn project_from_base(
    mut out: BlendshapeArray,
    expr: &ExpressionState,
    facial: &UnifiedFacialState,
) -> BlendshapeArray {
    apply_emotion_projection(&mut out, expr);
    apply_eye_projection(&mut out, expr);
    if facial.profile != TrackingProfile::Raw {
        apply_duchenne_projection(&mut out);
        apply_palpebral_projection(&mut out, facial);
    }
    out
}

/// Pure projection enforcing active `screen-06` Ghost-Threshold comparator gates and blink lock.
#[must_use]
pub fn resolve_effective_blendshapes_with_thresholds(
    expr: &ExpressionState,
    facial: &UnifiedFacialState,
    thresholds: &BTreeMap<EmotionPreset, GhostThreshold>,
) -> BlendshapeArray {
    resolve_with_thresholds_and_sensitivity(expr, facial, thresholds, DEFAULT_SENSITIVITY)
}

/// Pure projection for full [`AppState`], applying `tracking_tuning.global_sensitivity` and Ghost-Thresholds.
#[must_use]
pub fn resolve_effective_blendshapes_for_state(state: &AppState) -> BlendshapeArray {
    resolve_with_thresholds_and_sensitivity(
        &state.expression,
        &state.facial,
        &state.expression_thresholds,
        state.tracking_tuning.global_sensitivity,
    )
}

fn resolve_with_thresholds_and_sensitivity(
    expr: &ExpressionState,
    facial: &UnifiedFacialState,
    thresholds: &BTreeMap<EmotionPreset, GhostThreshold>,
    sensitivity: UnitFloat,
) -> BlendshapeArray {
    let scaled = expr
        .tracked_blendshapes
        .scaled(tracking_sensitivity_multiplier(sensitivity));
    let mut out = project_from_base(scaled, expr, facial);
    let mut suppress_blink = false;
    for (preset, shape) in [
        (EmotionPreset::Surprised, ArkitBlendshape::JawOpen),
        (EmotionPreset::Happy, ArkitBlendshape::BrowInnerUp),
    ] {
        if let Some(rule) = thresholds.get(&preset) {
            if rule.is_triggered(scaled.get(shape)) {
                suppress_blink |= rule.disable_blink_while_active;
            } else {
                out.set(shape, UnitFloat::ZERO);
            }
        }
    }
    if suppress_blink {
        out.set(
            ArkitBlendshape::EyeBlinkLeft,
            scaled.get(ArkitBlendshape::EyeBlinkLeft),
        );
        out.set(
            ArkitBlendshape::EyeBlinkRight,
            scaled.get(ArkitBlendshape::EyeBlinkRight),
        );
    }
    out
}

const fn set_max(out: &mut BlendshapeArray, shape: ArkitBlendshape, weight: f32) {
    let next = out.get(shape).get().max(weight);
    out.set(shape, UnitFloat::clamped(next));
}

fn apply_emotion_projection(out: &mut BlendshapeArray, expr: &ExpressionState) {
    let w = expr.current_emotion_weight.get();
    if w <= 0.0 {
        return;
    }
    match expr.emotion {
        EmotionPreset::Neutral => {}
        EmotionPreset::Happy => {
            set_max(out, ArkitBlendshape::MouthSmileLeft, w);
            set_max(out, ArkitBlendshape::MouthSmileRight, w);
        }
        EmotionPreset::Angry => {
            set_max(out, ArkitBlendshape::BrowDownLeft, w);
            set_max(out, ArkitBlendshape::BrowDownRight, w);
        }
        EmotionPreset::Sad => {
            set_max(out, ArkitBlendshape::MouthFrownLeft, w);
            set_max(out, ArkitBlendshape::MouthFrownRight, w);
        }
        EmotionPreset::Relaxed => {
            set_max(out, ArkitBlendshape::EyeSquintLeft, w);
            set_max(out, ArkitBlendshape::EyeSquintRight, w);
        }
        EmotionPreset::Surprised => {
            set_max(out, ArkitBlendshape::EyeWideLeft, w);
            set_max(out, ArkitBlendshape::EyeWideRight, w);
            set_max(out, ArkitBlendshape::JawOpen, w);
        }
    }
}

fn apply_eye_projection(out: &mut BlendshapeArray, expr: &ExpressionState) {
    let blink = current_auto_blink_weight(expr);
    set_max(out, ArkitBlendshape::EyeBlinkLeft, blink);
    set_max(out, ArkitBlendshape::EyeBlinkRight, blink);
    match expr.wink {
        WinkState::None => {}
        WinkState::Left => out.set(ArkitBlendshape::EyeBlinkLeft, UnitFloat::ONE),
        WinkState::Right => out.set(ArkitBlendshape::EyeBlinkRight, UnitFloat::ONE),
    }
}

fn apply_duchenne_projection(out: &mut BlendshapeArray) {
    let smile_l = out.get(ArkitBlendshape::MouthSmileLeft).get();
    let smile_r = out.get(ArkitBlendshape::MouthSmileRight).get();
    set_max(
        out,
        ArkitBlendshape::CheekSquintLeft,
        smile_l * DUCHENNE_RATIO,
    );
    set_max(
        out,
        ArkitBlendshape::CheekSquintRight,
        smile_r * DUCHENNE_RATIO,
    );
}

fn apply_palpebral_projection(out: &mut BlendshapeArray, facial: &UnifiedFacialState) {
    let k = facial.eyelid_coupling.get();
    let eye_y = f32::midpoint(facial.eye_left_y.get(), facial.eye_right_y.get());
    let wide_add = eye_y.max(0.0) * k * GAZE_UP_WIDE_RATIO;
    let wl = out.get(ArkitBlendshape::EyeWideLeft).get() + wide_add;
    let wr = out.get(ArkitBlendshape::EyeWideRight).get() + wide_add;
    out.set(ArkitBlendshape::EyeWideLeft, UnitFloat::clamped(wl));
    out.set(ArkitBlendshape::EyeWideRight, UnitFloat::clamped(wr));
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        ArkitBlendshape, EmotionPreset, ExpressionState, UnifiedFacialState, UnitFloat, WinkState,
    };

    use super::{resolve_effective_blendshapes, tracking_sensitivity_multiplier};

    #[test]
    fn composes_emotion_and_wink_without_mutating_tracked() {
        assert!((tracking_sensitivity_multiplier(UnitFloat::ZERO) - 0.4).abs() < 1e-6);
        assert!((tracking_sensitivity_multiplier(UnitFloat::clamped(0.5)) - 1.0).abs() < 1e-6);
        assert!((tracking_sensitivity_multiplier(UnitFloat::ONE) - 2.0).abs() < 1e-6);
        let expr = ExpressionState {
            emotion: EmotionPreset::Happy,
            current_emotion_weight: UnitFloat::clamped(0.7),
            wink: WinkState::Right,
            ..ExpressionState::default()
        };
        let eff = resolve_effective_blendshapes(&expr, &UnifiedFacialState::default());
        assert_eq!(eff.get(ArkitBlendshape::EyeBlinkRight), UnitFloat::ONE);
        assert!(eff.get(ArkitBlendshape::MouthSmileLeft).get() > 0.69);
        assert_eq!(
            expr.tracked_blendshapes
                .get(ArkitBlendshape::MouthSmileLeft),
            UnitFloat::ZERO
        );
    }
}
