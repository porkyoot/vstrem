//! Pure effective 52-blendshape projection from `tracked_blendshapes`, emotions, blinks, and ocular coupling.

use std::collections::BTreeMap;

use vstrem_domain::{
    ArkitBlendshape, BlendshapeArray, EmotionPreset, ExpressionState, GhostThreshold,
    TrackingProfile, UnifiedFacialState, UnitFloat, WinkState,
};

use crate::expression::current_auto_blink_weight;

const DUCHENNE_RATIO: f32 = 0.45;
const GAZE_UP_WIDE_RATIO: f32 = 0.5;

/// Pure projection composing `tracked_blendshapes`, `auto_blink`, `wink`,
/// `current_emotion_weight`, Duchenne coupling, and palpebral coupling without mutating `expr`.
#[must_use]
pub fn resolve_effective_blendshapes(
    expr: &ExpressionState,
    facial: &UnifiedFacialState,
) -> BlendshapeArray {
    let mut out = expr.tracked_blendshapes;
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
    let mut out = resolve_effective_blendshapes(expr, facial);
    let mut suppress_blink = false;
    for (preset, shape) in [
        (EmotionPreset::Surprised, ArkitBlendshape::JawOpen),
        (EmotionPreset::Happy, ArkitBlendshape::BrowInnerUp),
    ] {
        if let Some(rule) = thresholds.get(&preset) {
            let raw = expr.tracked_blendshapes.get(shape);
            if rule.is_triggered(raw) {
                suppress_blink |= rule.disable_blink_while_active;
            } else {
                out.set(shape, UnitFloat::ZERO);
            }
        }
    }
    if suppress_blink {
        out.set(
            ArkitBlendshape::EyeBlinkLeft,
            expr.tracked_blendshapes.get(ArkitBlendshape::EyeBlinkLeft),
        );
        out.set(
            ArkitBlendshape::EyeBlinkRight,
            expr.tracked_blendshapes.get(ArkitBlendshape::EyeBlinkRight),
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
    use std::collections::BTreeMap;

    use vstrem_domain::{
        ArkitBlendshape, EmotionPreset, ExpressionState, GhostThreshold, ThresholdComparator,
        UnifiedFacialState, UnitFloat, WinkState,
    };

    use super::{resolve_effective_blendshapes, resolve_effective_blendshapes_with_thresholds};

    #[test]
    fn composes_emotion_and_wink_without_mutating_tracked() {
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

    #[test]
    fn threshold_gate_suppresses_below_and_passes_above_with_blink_lock() {
        let mut expr = ExpressionState {
            blink_phase_s: 0.08,
            ..ExpressionState::default()
        };
        expr.tracked_blendshapes
            .set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.72));
        let facial = UnifiedFacialState::default();
        let mut rules = BTreeMap::new();
        rules.insert(
            EmotionPreset::Surprised,
            GhostThreshold {
                comparator: ThresholdComparator::GreaterOrEqual,
                threshold: UnitFloat::clamped(0.85),
                disable_blink_while_active: true,
            },
        );
        let blocked = resolve_effective_blendshapes_with_thresholds(&expr, &facial, &rules);
        assert_eq!(blocked.get(ArkitBlendshape::JawOpen), UnitFloat::ZERO);
        assert!(blocked.get(ArkitBlendshape::EyeBlinkLeft).get() > 0.5);

        rules.insert(
            EmotionPreset::Surprised,
            GhostThreshold {
                comparator: ThresholdComparator::GreaterOrEqual,
                threshold: UnitFloat::clamped(0.50),
                disable_blink_while_active: true,
            },
        );
        let open = resolve_effective_blendshapes_with_thresholds(&expr, &facial, &rules);
        assert!((open.get(ArkitBlendshape::JawOpen).get() - 0.72).abs() < 1e-5);
        assert_eq!(open.get(ArkitBlendshape::EyeBlinkLeft), UnitFloat::ZERO);
        assert_eq!(open.get(ArkitBlendshape::EyeBlinkRight), UnitFloat::ZERO);
    }
}
