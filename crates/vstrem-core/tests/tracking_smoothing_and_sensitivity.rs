//! TDD unit & property tests for `kalman_smoothing` pose fusion and `global_sensitivity` scaling.

use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use proptest::prelude::*;
use vstrem_core::{
    facial::{
        resolve_effective_blendshapes_for_state, resolve_effective_blendshapes_with_sensitivity,
        resolve_effective_blendshapes_with_thresholds, resolve_vrm_presets_for_state,
        tracking_sensitivity_multiplier,
    },
    motion::{pose_smooth_rate, tick, tick_with_smoothing},
    reduce,
};
use vstrem_domain::{
    AppEvent, AppState, ArkitBlendshape, DeltaTime, DomainError, EmotionPreset, ExpressionState,
    GhostThreshold, OscStatus, ThresholdComparator, UnifiedFacialState, UnitFloat,
};

#[test]
fn pose_smooth_rate_matches_exact_anchors_and_damps_oscillations() -> Result<(), DomainError> {
    assert!((pose_smooth_rate(UnitFloat::ZERO) - 42.0).abs() < 1e-5);
    assert!((pose_smooth_rate(UnitFloat::clamped(0.35)) - 14.0).abs() < 1e-5);
    assert!((pose_smooth_rate(UnitFloat::ONE) - 2.8).abs() < 1e-5);

    let mut raw_state = AppState::default();
    let mut smooth_state = AppState::default();
    (raw_state, _) = reduce(
        &raw_state,
        AppEvent::SetKalmanSmoothing(UnitFloat::clamped(0.05)),
    );
    (smooth_state, _) = reduce(
        &smooth_state,
        AppEvent::SetKalmanSmoothing(UnitFloat::clamped(0.95)),
    );
    let dt = DeltaTime::new(1.0 / 60.0)?;
    let mut max_raw = 0.0_f32;
    let mut max_smooth = 0.0_f32;
    for step in 0..30_u32 {
        let sign = if step % 2 == 0 { 1.0 } else { -1.0 };
        let jitter = Quat::from_rotation_y(sign * 0.35);
        (raw_state, _) = reduce(&raw_state, AppEvent::SetHeadRotation(jitter));
        (raw_state, _) = reduce(&raw_state, AppEvent::Tick(dt));
        (smooth_state, _) = reduce(&smooth_state, AppEvent::SetHeadRotation(jitter));
        (smooth_state, _) = reduce(&smooth_state, AppEvent::Tick(dt));
        max_raw = max_raw.max(raw_state.motion.head_rotation.angle_between(Quat::IDENTITY));
        max_smooth = max_smooth.max(
            smooth_state
                .motion
                .head_rotation
                .angle_between(Quat::IDENTITY),
        );
    }
    assert!(max_smooth < max_raw * 0.4);
    Ok(())
}

#[test]
fn osc_root_pose_clamps_and_timeout_decays() {
    let mut state = AppState::default();
    (state, _) = reduce(
        &state,
        AppEvent::SetOscStatus(OscStatus::Receiving { port: 9000 }),
    );
    let target_rot = Quat::from_rotation_y(0.8);
    (state, _) = reduce(&state, AppEvent::SetHeadRotation(target_rot));
    assert!((state.motion.osc_head_target - target_rot).length() < 1e-5);
    (state, _) = reduce(
        &state,
        AppEvent::SetRootPose {
            position: Vec3::new(-20.0, 2.0, 0.0),
            rotation: Quat::from_rotation_z(0.5),
        },
    );
    assert!((state.motion.osc_root_target.x - (-10.0)).abs() < 1e-5);

    state.motion.osc_silence_s = 1.4;
    tick(&mut state.motion, 0.1, true);
    assert_eq!(state.motion.osc_status, OscStatus::Listening { port: 9000 });
    let decay = 1.0 - (-0.1_f32 * 3.0).exp();
    let expected_x = -10.0 * (1.0 - decay);
    assert!((state.motion.osc_root_target.x - expected_x).abs() < 1e-3);
    assert!((state.motion.root_position.x - expected_x).abs() < 1e-3);
}

#[test]
fn breathing_clamps_and_recalibrate_resets_motion() {
    let mut state = AppState::default();
    (state, _) = reduce(
        &state,
        AppEvent::SetBreathing {
            rate_hz: 5.0,
            amplitude: UnitFloat::clamped(0.6),
        },
    );
    assert!((state.motion.breathing_rate_hz - 2.0).abs() < f32::EPSILON);
    assert!((state.motion.breathing_amplitude.get() - 0.6).abs() < f32::EPSILON);
    (state, _) = reduce(
        &state,
        AppEvent::SetBreathing {
            rate_hz: f32::NAN,
            amplitude: UnitFloat::clamped(0.4),
        },
    );
    assert!((state.motion.breathing_rate_hz - 2.0).abs() < f32::EPSILON);

    (state, _) = reduce(&state, AppEvent::RecalibratePose);
    assert_eq!(state.motion.root_position, Vec3::ZERO);
    assert_eq!(state.motion.head_rotation, Quat::IDENTITY);
    assert_eq!(state.motion.osc_head_target, Quat::IDENTITY);
    assert_eq!(state.motion.osc_root_target, Vec3::ZERO);
    assert!((state.motion.osc_silence_s).abs() < f32::EPSILON);

    let mut m = state.motion;
    tick_with_smoothing(&mut m, 0.0, false, UnitFloat::ONE);
    assert!((m.breathing_phase_rad - state.motion.breathing_phase_rad).abs() < f32::EPSILON);
}

#[test]
fn global_sensitivity_scales_projected_blendshapes_and_threshold_gates() {
    let mut expr = ExpressionState {
        blink_phase_s: 0.08,
        ..ExpressionState::default()
    };
    expr.tracked_blendshapes
        .set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.40));
    let facial = UnifiedFacialState::default();

    let low = resolve_effective_blendshapes_with_sensitivity(&expr, &facial, UnitFloat::ZERO);
    let mid =
        resolve_effective_blendshapes_with_sensitivity(&expr, &facial, UnitFloat::clamped(0.50));
    let high = resolve_effective_blendshapes_with_sensitivity(&expr, &facial, UnitFloat::ONE);
    assert!((low.get(ArkitBlendshape::JawOpen).get() - 0.16).abs() < 1e-5);
    assert!((mid.get(ArkitBlendshape::JawOpen).get() - 0.40).abs() < 1e-5);
    assert!((high.get(ArkitBlendshape::JawOpen).get() - 0.80).abs() < 1e-5);
    assert!((expr.tracked_blendshapes.get(ArkitBlendshape::JawOpen).get() - 0.40).abs() < 1e-5);

    let mut rules = BTreeMap::new();
    rules.insert(
        EmotionPreset::Surprised,
        GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(0.55),
            disable_blink_while_active: true,
        },
    );
    let blocked = resolve_effective_blendshapes_with_thresholds(&expr, &facial, &rules);
    assert_eq!(blocked.get(ArkitBlendshape::JawOpen), UnitFloat::ZERO);
    assert!(blocked.get(ArkitBlendshape::EyeBlinkLeft).get() > 0.5);

    let mut state = AppState {
        expression: expr,
        facial,
        expression_thresholds: rules,
        ..AppState::default()
    };
    (state, _) = reduce(&state, AppEvent::SetTrackingSensitivity(UnitFloat::ONE));
    let open = resolve_effective_blendshapes_for_state(&state);
    assert!((open.get(ArkitBlendshape::JawOpen).get() - 0.80).abs() < 1e-5);
    assert_eq!(open.get(ArkitBlendshape::EyeBlinkLeft), UnitFloat::ZERO);
    assert_eq!(open.get(ArkitBlendshape::EyeBlinkRight), UnitFloat::ZERO);
    assert!((resolve_vrm_presets_for_state(&state).aa - 0.80).abs() < 1e-5);
}

proptest! {
    #[test]
    fn pose_smooth_rate_is_strictly_monotone_decreasing(a in 0.0_f32..0.999_f32, delta in 0.001_f32..1.0_f32) {
        let b = (a + delta).min(1.0);
        prop_assume!(b > a + 1e-4);
        let ra = pose_smooth_rate(UnitFloat::clamped(a));
        let rb = pose_smooth_rate(UnitFloat::clamped(b));
        prop_assert!(ra > rb);
        prop_assert!((2.8..=42.0).contains(&ra));
        prop_assert!((2.8..=42.0).contains(&rb));
    }

    #[test]
    fn tracking_sensitivity_multiplier_is_strictly_monotone_increasing(a in 0.0_f32..0.999_f32, delta in 0.001_f32..1.0_f32) {
        let b = (a + delta).min(1.0);
        prop_assume!(b > a + 1e-4);
        let ma = tracking_sensitivity_multiplier(UnitFloat::clamped(a));
        let mb = tracking_sensitivity_multiplier(UnitFloat::clamped(b));
        prop_assert!(mb > ma);
        prop_assert!((0.4..=2.0).contains(&ma));
        prop_assert!((0.4..=2.0).contains(&mb));
    }
}
