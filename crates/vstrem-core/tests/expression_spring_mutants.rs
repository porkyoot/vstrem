//! Mutant-killing tests for `expression` spring damping, blink duration, and interval scaling.

use vstrem_core::reduce;
use vstrem_domain::{AppEvent, AppState, AutoBlinkMode, DeltaTime, EmotionPreset, UnitFloat};

fn tick_n(state: &mut AppState, dt_s: f32, steps: usize) {
    let Ok(dt) = DeltaTime::new(dt_s) else {
        return;
    };
    for _ in 0..steps {
        let (next, _) = reduce(state, AppEvent::Tick(dt));
        *state = next;
    }
}

#[test]
fn blink_speed_and_interval_scale_duration_and_timer_bounds() {
    let mut fast = AppState::default();
    fast.expression.auto_blink = AutoBlinkMode::Enabled;
    fast.expression.blink_speed = UnitFloat::ONE;
    fast.expression.blink_interval = UnitFloat::ONE;
    fast.expression.blink_timer_s = 0.01;
    tick_n(&mut fast, 0.05, 1);
    assert!(fast.expression.blink_phase_s > 0.0);
    // Duration at blink_speed=1.0 is 0.08s, so one more 0.05s tick completes the blink
    // and schedules blink_timer_s inside [3.5, 10.5] (blink_interval=1.0 -> scale=1.75).
    tick_n(&mut fast, 0.05, 1);
    assert!(fast.expression.blink_phase_s.abs() < 1e-5);
    assert!(fast.expression.blink_timer_s >= 3.5);
    assert!(fast.expression.blink_timer_s <= 10.5);

    let mut mid = AppState::default();
    mid.expression.blink_speed = UnitFloat::clamped(0.5);
    mid.expression.blink_timer_s = 0.01;
    tick_n(&mut mid, 0.05, 2);
    // Duration at blink_speed=0.5 is 0.16s, so after 0.10s blink is still active.
    assert!(mid.expression.blink_phase_s > 0.05);

    let mut slow = AppState {
        rng: vstrem_domain::RngState::new(42),
        ..AppState::default()
    };
    slow.expression.blink_speed = UnitFloat::ZERO;
    slow.expression.blink_interval = UnitFloat::ZERO;
    slow.expression.blink_timer_s = 0.01;
    tick_n(&mut slow, 0.1, 1);
    assert!(slow.expression.blink_phase_s > 0.0);
    // At blink_speed=0.0 duration is 0.28s; after 0.25s it is still open (kills <= -> > which gives 0.24s).
    tick_n(&mut slow, 0.15, 1);
    assert!(slow.expression.blink_phase_s > 0.20);
    // Finish blink (0.35s >= 0.28s): at blink_interval=0.0, scale=0.25 -> exact timer from RNG.
    let mut ref_rng = slow.rng;
    let expected_timer = ref_rng.next_unit_f32().mul_add(1.0, 0.5);
    tick_n(&mut slow, 0.1, 1);
    assert!(slow.expression.blink_phase_s.abs() < 1e-5);
    assert!((slow.expression.blink_timer_s - expected_timer).abs() < 1e-5);
}

#[test]
fn emotion_spring_respects_mixer_sensitivity_and_damping_overshoot_boundary() {
    let mut reduced = AppState {
        reduced_motion: true,
        ..AppState::default()
    };
    reduced.expression.emotion = EmotionPreset::Happy;
    reduced.expression.emotion_weight = UnitFloat::ONE;
    reduced.tracking_tuning.mixer_sensitivity = UnitFloat::clamped(0.5);
    tick_n(&mut reduced, 0.05, 1);
    assert!((reduced.expression.current_emotion_weight.get() - 0.5).abs() < 1e-5);

    let mut damped = AppState::default();
    damped.expression.emotion = EmotionPreset::Happy;
    damped.expression.emotion_weight = UnitFloat::clamped(0.5);
    damped.tracking_tuning.transition_stiffness = 800.0;
    damped.tracking_tuning.transition_damping = 1.0;
    tick_n(&mut damped, 0.02, 8);
    assert!(damped.expression.current_emotion_weight.get() <= 0.5 + 1e-5);

    let mut underdamped = AppState::default();
    underdamped.expression.emotion = EmotionPreset::Happy;
    underdamped.expression.emotion_weight = UnitFloat::clamped(0.5);
    underdamped.tracking_tuning.transition_stiffness = 800.0;
    underdamped.tracking_tuning.transition_damping = 0.2;
    let mut max_w = 0.0_f32;
    for _ in 0..16 {
        tick_n(&mut underdamped, 0.015, 1);
        max_w = max_w.max(underdamped.expression.current_emotion_weight.get());
    }
    assert!(
        max_w > 0.55,
        "underdamped spring must overshoot target 0.5, got {max_w}"
    );
}
