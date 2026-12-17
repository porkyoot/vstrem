//! Pure 52-blendshape `ARKit` expression mixer, deterministic auto-blink, winks, and emotions.

use core::f32::consts::PI;

use vstrem_domain::{
    ArkitBlendshape, AutoBlinkMode, EmotionPreset, ExpressionState, RngState, UnitFloat, WinkState,
};

const BLINK_DURATION_S: f32 = 0.16;
const MIN_BLINK_INTERVAL_S: f32 = 2.0;
const BLINK_INTERVAL_SPAN_S: f32 = 4.0;
const EMOTION_SMOOTH_RATE: f32 = 10.0;

fn tracking_timeout_s(timeout_ms: u32) -> f32 {
    let clamped = u16::try_from(timeout_ms.min(60_000)).unwrap_or(60_000);
    f32::from(clamped) * 0.001
}

/// Sets the target VRM emotion preset and blend weight.
pub const fn set_emotion(expr: &mut ExpressionState, preset: EmotionPreset, weight: UnitFloat) {
    expr.emotion = preset;
    expr.emotion_weight = weight;
}

/// Overrides an `ARKit` blendshape weight and pauses auto-blink when eye blink shapes are driven.
pub fn set_blendshape(expr: &mut ExpressionState, shape: ArkitBlendshape, weight: UnitFloat) {
    expr.tracked_blendshapes.set(shape, weight);
    if matches!(
        shape,
        ArkitBlendshape::EyeBlinkLeft | ArkitBlendshape::EyeBlinkRight
    ) {
        expr.osc_eye_override_s = tracking_timeout_s(expr.tracking_timeout_ms);
    }
}

/// Sets or clears a manual left/right wink override.
pub const fn set_wink(expr: &mut ExpressionState, wink: WinkState) {
    expr.wink = wink;
}

/// Enables or disables deterministic auto-blink.
pub const fn set_auto_blink(expr: &mut ExpressionState, mode: AutoBlinkMode) {
    expr.auto_blink = mode;
}

/// Advances auto-blink and damped emotion superposition by `dt_s` seconds without mutating `tracked_blendshapes`.
pub fn tick(expr: &mut ExpressionState, rng: &mut RngState, dt_s: f32, reduced_motion: bool) {
    if !dt_s.is_finite() || dt_s <= 0.0 {
        return;
    }
    let dt = dt_s.min(10.0);
    update_emotion_damping(expr, dt, reduced_motion);
    expr.osc_eye_override_s = (expr.osc_eye_override_s - dt).max(0.0);
    advance_auto_blink(expr, rng, dt);
}

/// Computes the instantaneous procedural auto-blink weight in `[0.0, 1.0]` when active.
#[must_use]
pub fn current_auto_blink_weight(expr: &ExpressionState) -> f32 {
    if expr.auto_blink == AutoBlinkMode::Disabled
        || expr.osc_eye_override_s > 0.0
        || expr.blink_phase_s <= 0.0
    {
        return 0.0;
    }
    (PI * (expr.blink_phase_s / BLINK_DURATION_S))
        .sin()
        .clamp(0.0, 1.0)
}

fn update_emotion_damping(expr: &mut ExpressionState, dt: f32, reduced_motion: bool) {
    let target = expr.emotion_weight.get();
    let next = if reduced_motion {
        target
    } else {
        let alpha = (1.0 - (-dt * EMOTION_SMOOTH_RATE).exp()).clamp(0.0, 1.0);
        let current = expr.current_emotion_weight.get();
        (target - current).mul_add(alpha, current)
    };
    expr.current_emotion_weight = UnitFloat::clamped(next);
}

fn advance_auto_blink(expr: &mut ExpressionState, rng: &mut RngState, dt: f32) {
    if expr.auto_blink == AutoBlinkMode::Disabled || expr.osc_eye_override_s > 0.0 {
        expr.blink_phase_s = 0.0;
        return;
    }
    if expr.blink_phase_s > 0.0 {
        expr.blink_phase_s += dt;
        if expr.blink_phase_s >= BLINK_DURATION_S {
            expr.blink_phase_s = 0.0;
            expr.blink_timer_s = rng
                .next_unit_f32()
                .mul_add(BLINK_INTERVAL_SPAN_S, MIN_BLINK_INTERVAL_S);
        }
    } else {
        expr.blink_timer_s -= dt;
        if expr.blink_timer_s <= 0.0 {
            expr.blink_phase_s = dt.min(BLINK_DURATION_S * 0.5);
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        ArkitBlendshape, AutoBlinkMode, EmotionPreset, ExpressionState, RngState, UnitFloat,
        WinkState,
    };

    use super::{
        current_auto_blink_weight, set_auto_blink, set_blendshape, set_emotion, set_wink, tick,
    };

    #[test]
    fn auto_blink_full_cycle_and_osc_override_decay() {
        let mut expr = ExpressionState::default();
        let mut rng = RngState::new(7);
        tick(&mut expr, &mut rng, f32::NAN, false);
        assert!((expr.blink_timer_s - 3.0).abs() < f32::EPSILON);

        expr.blink_timer_s = 0.05;
        tick(&mut expr, &mut rng, 0.04, false);
        assert!((expr.blink_phase_s).abs() < f32::EPSILON);
        tick(&mut expr, &mut rng, 0.04, false);
        assert!((expr.blink_phase_s - 0.04).abs() < 1e-5);
        let expected_blink = (core::f32::consts::PI * 0.25).sin();
        let actual_blink = current_auto_blink_weight(&expr);
        assert!((actual_blink - expected_blink).abs() < 1e-4);
        assert_eq!(
            expr.tracked_blendshapes.get(ArkitBlendshape::EyeBlinkLeft),
            UnitFloat::ZERO
        );
        tick(&mut expr, &mut rng, 0.08, false);
        assert!((expr.blink_phase_s - 0.12).abs() < 1e-5);
        tick(&mut expr, &mut rng, 0.05, false);
        assert!((expr.blink_phase_s).abs() < f32::EPSILON);
        assert!(expr.blink_timer_s >= 2.0);

        // Large dt clamps initial blink_phase_s to BLINK_DURATION_S * 0.5 (0.08).
        expr.blink_timer_s = 0.01;
        tick(&mut expr, &mut rng, 0.2, false);
        assert!((expr.blink_phase_s - 0.08).abs() < 1e-5);

        set_blendshape(
            &mut expr,
            ArkitBlendshape::EyeBlinkLeft,
            UnitFloat::clamped(0.3),
        );
        expr.blink_timer_s = 0.01;
        tick(&mut expr, &mut rng, 0.02, false);
        assert!((expr.osc_eye_override_s - 0.98).abs() < 1e-5);
        assert!((expr.blink_phase_s).abs() < f32::EPSILON);

        expr.osc_eye_override_s = 0.0;
        expr.blink_timer_s = 0.01;
        set_auto_blink(&mut expr, AutoBlinkMode::Disabled);
        expr.blink_phase_s = 0.08;
        assert!(current_auto_blink_weight(&expr).abs() < f32::EPSILON);
        tick(&mut expr, &mut rng, 0.2, false);
        assert!((expr.blink_phase_s).abs() < f32::EPSILON);

        set_auto_blink(&mut expr, AutoBlinkMode::Enabled);
        expr.osc_eye_override_s = 0.5;
        expr.blink_phase_s = 0.08;
        assert!(current_auto_blink_weight(&expr).abs() < f32::EPSILON);
        expr.osc_eye_override_s = 0.0;
        assert!((current_auto_blink_weight(&expr) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn wink_and_damped_emotions_decrease_and_increase_cleanly() {
        let mut expr = ExpressionState::default();
        let mut rng = RngState::new(9);
        set_emotion(&mut expr, EmotionPreset::Happy, UnitFloat::ONE);
        set_wink(&mut expr, WinkState::Right);
        tick(&mut expr, &mut rng, 0.1, false);
        let raised = expr.current_emotion_weight.get();
        assert!(raised > 0.5 && raised < 0.8);
        assert_eq!(expr.wink, WinkState::Right);
        set_emotion(&mut expr, EmotionPreset::Happy, UnitFloat::ZERO);
        tick(&mut expr, &mut rng, 0.1, false);
        assert!(expr.current_emotion_weight.get() < raised);
    }
}
