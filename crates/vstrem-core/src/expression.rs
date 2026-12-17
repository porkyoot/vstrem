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
    expr.blendshapes.insert(shape, weight);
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

/// Advances auto-blink, damped emotion superposition, and wink overrides by `dt_s` seconds.
pub fn tick(expr: &mut ExpressionState, rng: &mut RngState, dt_s: f32, reduced_motion: bool) {
    if !dt_s.is_finite() || dt_s <= 0.0 {
        return;
    }
    let dt = dt_s.min(10.0);
    update_emotion_damping(expr, dt, reduced_motion);
    expr.osc_eye_override_s = (expr.osc_eye_override_s - dt).max(0.0);

    let auto_blink_weight = advance_auto_blink(expr, rng, dt);
    apply_eye_weights(expr, auto_blink_weight);
    apply_emotion_shapes(expr);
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

fn advance_auto_blink(expr: &mut ExpressionState, rng: &mut RngState, dt: f32) -> Option<f32> {
    if expr.auto_blink == AutoBlinkMode::Disabled || expr.osc_eye_override_s > 0.0 {
        expr.blink_phase_s = 0.0;
        return None;
    }
    if expr.blink_phase_s > 0.0 {
        expr.blink_phase_s += dt;
        if expr.blink_phase_s >= BLINK_DURATION_S {
            expr.blink_phase_s = 0.0;
            expr.blink_timer_s = rng
                .next_unit_f32()
                .mul_add(BLINK_INTERVAL_SPAN_S, MIN_BLINK_INTERVAL_S);
            return Some(0.0);
        }
    } else {
        expr.blink_timer_s -= dt;
        if expr.blink_timer_s <= 0.0 {
            expr.blink_phase_s = dt.min(BLINK_DURATION_S * 0.5);
        }
    }
    let weight = (PI * (expr.blink_phase_s / BLINK_DURATION_S))
        .sin()
        .clamp(0.0, 1.0);
    Some(weight)
}

fn apply_eye_weights(expr: &mut ExpressionState, auto_blink_weight: Option<f32>) {
    if let Some(blink) = auto_blink_weight {
        let w = UnitFloat::clamped(blink);
        expr.blendshapes.insert(ArkitBlendshape::EyeBlinkLeft, w);
        expr.blendshapes.insert(ArkitBlendshape::EyeBlinkRight, w);
    }
    match expr.wink {
        WinkState::None => {}
        WinkState::Left => {
            expr.blendshapes
                .insert(ArkitBlendshape::EyeBlinkLeft, UnitFloat::ONE);
        }
        WinkState::Right => {
            expr.blendshapes
                .insert(ArkitBlendshape::EyeBlinkRight, UnitFloat::ONE);
        }
    }
}

fn apply_emotion_shapes(expr: &mut ExpressionState) {
    let w = expr.current_emotion_weight;
    match expr.emotion {
        EmotionPreset::Neutral => {}
        EmotionPreset::Happy => {
            expr.blendshapes.insert(ArkitBlendshape::MouthSmileLeft, w);
            expr.blendshapes.insert(ArkitBlendshape::MouthSmileRight, w);
        }
        EmotionPreset::Angry => {
            expr.blendshapes.insert(ArkitBlendshape::BrowDownLeft, w);
            expr.blendshapes.insert(ArkitBlendshape::BrowDownRight, w);
        }
        EmotionPreset::Sad => {
            expr.blendshapes.insert(ArkitBlendshape::MouthFrownLeft, w);
            expr.blendshapes.insert(ArkitBlendshape::MouthFrownRight, w);
        }
        EmotionPreset::Relaxed => {
            expr.blendshapes.insert(ArkitBlendshape::EyeSquintLeft, w);
            expr.blendshapes.insert(ArkitBlendshape::EyeSquintRight, w);
        }
        EmotionPreset::Surprised => {
            expr.blendshapes.insert(ArkitBlendshape::EyeWideLeft, w);
            expr.blendshapes.insert(ArkitBlendshape::EyeWideRight, w);
            expr.blendshapes.insert(ArkitBlendshape::JawOpen, w);
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        ArkitBlendshape, AutoBlinkMode, EmotionPreset, ExpressionState, RngState, UnitFloat,
        WinkState,
    };

    use super::{set_auto_blink, set_blendshape, set_emotion, set_wink, tick};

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
        let actual_blink = expr
            .blendshapes
            .get(&ArkitBlendshape::EyeBlinkLeft)
            .copied()
            .unwrap_or(UnitFloat::ZERO)
            .get();
        assert!((actual_blink - expected_blink).abs() < 1e-4);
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
        tick(&mut expr, &mut rng, 0.2, false);
        assert!((expr.blink_phase_s).abs() < f32::EPSILON);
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
        assert_eq!(
            expr.blendshapes.get(&ArkitBlendshape::EyeBlinkRight),
            Some(&UnitFloat::ONE)
        );
        assert!(
            expr.blendshapes
                .get(&ArkitBlendshape::MouthSmileLeft)
                .copied()
                .unwrap_or(UnitFloat::ZERO)
                .get()
                > 0.5
        );
        set_emotion(&mut expr, EmotionPreset::Happy, UnitFloat::ZERO);
        tick(&mut expr, &mut rng, 0.1, false);
        assert!(expr.current_emotion_weight.get() < raised);
    }
}
