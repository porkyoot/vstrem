//! Pure 52-blendshape `ARKit` expression mixer, deterministic auto-blink, winks, and emotions.

use core::f32::consts::PI;

use vstrem_domain::{
    ArkitBlendshape, AutoBlinkMode, EmotionPreset, ExpressionState, RngState, Spring1D, UnitFloat,
    WinkState,
};
use vstrem_tokens::SpringSpec;

const DEFAULT_STIFFNESS: f32 = 380.0;
const DEFAULT_DAMPING: f32 = 0.85;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ExpressionSpringCfg {
    pub stiffness: f32,
    pub damping_ratio: f32,
    pub mixer_sensitivity: UnitFloat,
    pub reduced_motion: bool,
}

fn blink_duration_s(blink_speed: UnitFloat) -> f32 {
    let s = blink_speed.get();
    if s <= 0.5 {
        (s * 2.0).mul_add(-0.12, 0.28)
    } else {
        ((s - 0.5) * 2.0).mul_add(-0.08, 0.16)
    }
}

fn blink_interval_bounds_s(blink_interval: UnitFloat) -> (f32, f32) {
    let scale = blink_interval.get().mul_add(1.5, 0.25);
    (2.0 * scale, 4.0 * scale)
}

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

/// Advances auto-blink and damped emotion superposition by `dt_s` seconds using default spring tuning.
pub fn tick(expr: &mut ExpressionState, rng: &mut RngState, dt_s: f32, reduced_motion: bool) {
    tick_with_spring(
        expr,
        rng,
        dt_s,
        ExpressionSpringCfg {
            stiffness: DEFAULT_STIFFNESS,
            damping_ratio: DEFAULT_DAMPING,
            mixer_sensitivity: UnitFloat::ONE,
            reduced_motion,
        },
    );
}

pub(crate) fn tick_with_spring(
    expr: &mut ExpressionState,
    rng: &mut RngState,
    dt_s: f32,
    cfg: ExpressionSpringCfg,
) {
    if !dt_s.is_finite() || dt_s <= 0.0 {
        return;
    }
    let dt = dt_s.min(10.0);
    update_emotion_spring(expr, dt, cfg);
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
    let duration = blink_duration_s(expr.blink_speed);
    (PI * (expr.blink_phase_s / duration)).sin().clamp(0.0, 1.0)
}

fn update_emotion_spring(expr: &mut ExpressionState, dt: f32, cfg: ExpressionSpringCfg) {
    let target = (expr.emotion_weight.get() * cfg.mixer_sensitivity.get()).clamp(0.0, 1.0);
    if cfg.reduced_motion {
        expr.current_emotion_weight = UnitFloat::clamped(target);
        expr.emotion_velocity = 0.0;
        return;
    }
    let k = if cfg.stiffness.is_finite() {
        cfg.stiffness.clamp(60.0, 800.0)
    } else {
        DEFAULT_STIFFNESS
    };
    let zeta = if cfg.damping_ratio.is_finite() {
        cfg.damping_ratio.clamp(0.2, 1.8)
    } else {
        DEFAULT_DAMPING
    };
    let spec = SpringSpec {
        stiffness: k,
        damping_ratio: zeta,
        allow_overshoot: true,
    };
    let mut spring = Spring1D::from_state(
        expr.current_emotion_weight.get(),
        expr.emotion_velocity,
        target,
        spec,
    );
    spring.step(dt);
    expr.current_emotion_weight = UnitFloat::clamped(spring.value());
    expr.emotion_velocity = spring.velocity();
}

fn advance_auto_blink(expr: &mut ExpressionState, rng: &mut RngState, dt: f32) {
    if expr.auto_blink == AutoBlinkMode::Disabled || expr.osc_eye_override_s > 0.0 {
        expr.blink_phase_s = 0.0;
        return;
    }
    let duration = blink_duration_s(expr.blink_speed);
    if expr.blink_phase_s > 0.0 {
        expr.blink_phase_s += dt;
        if expr.blink_phase_s >= duration {
            expr.blink_phase_s = 0.0;
            let (min_s, span_s) = blink_interval_bounds_s(expr.blink_interval);
            expr.blink_timer_s = rng.next_unit_f32().mul_add(span_s, min_s);
        }
    } else {
        expr.blink_timer_s -= dt;
        if expr.blink_timer_s <= 0.0 {
            expr.blink_phase_s = dt.min(duration * 0.5);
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
        assert!((expr.osc_eye_override_s - 0.98).abs() < 1e-5 && expr.blink_phase_s == 0.0);

        expr.osc_eye_override_s = 0.0;
        expr.blink_timer_s = 0.01;
        set_auto_blink(&mut expr, AutoBlinkMode::Disabled);
        expr.blink_phase_s = 0.08;
        assert!(current_auto_blink_weight(&expr).abs() < f32::EPSILON);
        tick(&mut expr, &mut rng, 0.2, false);
        assert!(expr.blink_phase_s.abs() < f32::EPSILON);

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
        tick(&mut expr, &mut rng, 0.05, false);
        tick(&mut expr, &mut rng, 0.05, false);
        let raised = expr.current_emotion_weight.get();
        assert!(raised > 0.35 && raised <= 1.0);
        assert_eq!(expr.wink, WinkState::Right);
        set_emotion(&mut expr, EmotionPreset::Happy, UnitFloat::ZERO);
        for _ in 0..4 {
            tick(&mut expr, &mut rng, 0.05, false);
        }
        assert!(expr.current_emotion_weight.get() < raised);
    }
}
