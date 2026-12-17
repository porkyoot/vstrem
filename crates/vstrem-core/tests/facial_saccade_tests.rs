//! Analytical precision tests for `vstrem_core::facial::ocular` coupling, saccades, and vergence.

use glam::EulerRot;
use vstrem_core::facial::{
    clamp_vergence, resolve_effective_blendshapes, resolve_vrm_presets, tick_ocular_dynamics,
};
use vstrem_domain::{
    AppState, ArkitBlendshape, ExpressionState, SignedUnitFloat, TrackingProfile,
    UnifiedFacialState, UnitFloat,
};

#[test]
fn ocular_duchenne_and_downward_palpebral_coupling_exact() {
    let mut rm = AppState {
        reduced_motion: true,
        ..AppState::default()
    };
    rm.expression
        .tracked_blendshapes
        .set(ArkitBlendshape::EyeBlinkLeft, UnitFloat::clamped(0.5));
    tick_ocular_dynamics(&mut rm, 10);
    assert!((rm.facial.env_blink_left.get() - 0.5).abs() < 1e-5);

    let mut st = AppState::default();
    st.expression
        .tracked_blendshapes
        .set(ArkitBlendshape::MouthSmileLeft, UnitFloat::clamped(0.6));
    st.expression
        .tracked_blendshapes
        .set(ArkitBlendshape::MouthSmileRight, UnitFloat::clamped(0.8));
    st.facial.eye_left_y = SignedUnitFloat::clamped(-0.5);
    st.facial.eye_right_y = SignedUnitFloat::clamped(-0.5);
    st.facial.env_blink_right = UnitFloat::clamped(0.2);
    st.facial.gaze_silence_ms = 0;
    tick_ocular_dynamics(&mut st, 15);
    let st_eff = resolve_effective_blendshapes(&st.expression, &st.facial);
    assert!((st_eff.get(ArkitBlendshape::CheekSquintLeft).get() - 0.27).abs() < 1e-4);
    assert!((st_eff.get(ArkitBlendshape::CheekSquintRight).get() - 0.36).abs() < 1e-4);
    assert!((st.facial.env_blink_left.get() - 0.15).abs() < 1e-4);
    assert!(st.facial.env_blink_right.get() > 0.25);
}

#[test]
fn ocular_upward_gaze_and_vergence_clamp_exact() {
    let mut up = AppState::default();
    up.facial.eye_left_y = SignedUnitFloat::clamped(0.8);
    up.facial.eye_right_y = SignedUnitFloat::clamped(0.8);
    up.expression
        .tracked_blendshapes
        .set(ArkitBlendshape::EyeWideLeft, UnitFloat::clamped(0.1));
    up.expression
        .tracked_blendshapes
        .set(ArkitBlendshape::EyeWideRight, UnitFloat::clamped(0.2));
    up.facial.gaze_silence_ms = 0;
    tick_ocular_dynamics(&mut up, 10);
    let add = 0.8 * 0.30 * 0.5;
    let up_eff = resolve_effective_blendshapes(&up.expression, &up.facial);
    assert!((up_eff.get(ArkitBlendshape::EyeWideLeft).get() - (0.1 + add)).abs() < 1e-4);
    assert!((up_eff.get(ArkitBlendshape::EyeWideRight).get() - (0.2 + add)).abs() < 1e-4);
    assert_eq!(clamp_vergence(-0.9, -0.9), (-0.42, -0.42));
    let (cl, cr) = clamp_vergence(-0.1, 0.3);
    assert!((cl - 0.09).abs() < 1e-5 && (cr - 0.11).abs() < 1e-5);
    let (nl, nr) = clamp_vergence(0.1, 0.1);
    assert!((nl - 0.1).abs() < 1e-5 && (nr - 0.1).abs() < 1e-5);
}

#[test]
fn ocular_saccades_boundary_decay_and_prng_oracle() {
    let mut state = AppState::default();
    state.facial.gaze_silence_ms = 990;
    state.facial.eye_left_x = SignedUnitFloat::clamped(0.5);
    state.facial.eye_right_x = SignedUnitFloat::clamped(0.5);
    state.facial.saccade_offset_x = 0.02;
    state.facial.saccade_offset_y = -0.01;
    state.facial.saccade_timer_ms = 500;
    tick_ocular_dynamics(&mut state, 10);
    assert!(state.facial.saccade_offset_x > 0.015);
    assert!(
        state
            .motion
            .left_eye_rotation
            .to_euler(EulerRot::YXZ)
            .0
            .abs()
            < 0.05
    );

    state.facial.saccade_offset_x = 0.02;
    state.facial.saccade_offset_y = -0.01;
    state.facial.saccade_timer_ms = 500;
    tick_ocular_dynamics(&mut state, 120);
    let decay = (-1.0_f32).exp();
    assert!(
        0.02_f32
            .mul_add(-decay, state.facial.saccade_offset_x)
            .abs()
            < 1e-4
    );
    assert!(
        (-0.01_f32)
            .mul_add(-decay, state.facial.saccade_offset_y)
            .abs()
            < 1e-4
    );
    assert_eq!(state.facial.saccade_timer_ms, 380);

    let mut rng_oracle = state.rng;
    let exp_x = rng_oracle.next_unit_f32().mul_add(2.0, -1.0) * 0.026;
    let exp_y = rng_oracle.next_unit_f32().mul_add(2.0, -1.0) * 0.026 * 0.6;
    let expected_timer = u32::try_from(rng_oracle.next_u64() % 1_401)
        .unwrap_or(400)
        .saturating_add(400);
    tick_ocular_dynamics(&mut state, 400);
    assert!((state.facial.saccade_offset_x - exp_x).abs() < 1e-6);
    assert!((state.facial.saccade_offset_y - exp_y).abs() < 1e-6);
    assert_eq!(state.facial.saccade_timer_ms, expected_timer);
}

#[test]
fn ocular_saccade_guards_live_eye_bones_and_exact_vowels() {
    for mode in [0_u8, 1, 2, 3] {
        let mut g = AppState::default();
        g.facial.gaze_silence_ms = if mode == 3 { 500 } else { 2_000 };
        g.facial.saccade_offset_x = 0.02;
        if mode == 0 {
            g.facial.saccades_enabled = false;
        } else if mode == 1 {
            g.facial.profile = TrackingProfile::Raw;
        } else if mode == 2 {
            g.reduced_motion = true;
        }
        tick_ocular_dynamics(&mut g, 10);
        assert!(g.facial.saccade_offset_x.abs() < f32::EPSILON);
    }

    let mut live = AppState::default();
    live.facial.gaze_silence_ms = 0;
    live.facial.eye_left_x = SignedUnitFloat::clamped(0.5);
    live.facial.eye_right_x = SignedUnitFloat::clamped(0.5);
    live.facial.eye_left_y = SignedUnitFloat::clamped(0.5);
    live.facial.eye_right_y = SignedUnitFloat::clamped(-0.5);
    tick_ocular_dynamics(&mut live, 10);
    let ly = live.motion.left_eye_rotation.to_euler(EulerRot::YXZ);
    let ry = live.motion.right_eye_rotation.to_euler(EulerRot::YXZ);
    assert!((ly.0 - 0.21).abs() < 1e-3 && (ly.1 - (-0.15)).abs() < 1e-3);
    assert!((ry.0 - 0.21).abs() < 1e-3 && (ry.1 - 0.15).abs() < 1e-3);

    let clean_f = UnifiedFacialState::default();
    let mut e_oh = ExpressionState::default();
    e_oh.tracked_blendshapes
        .set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.5));
    e_oh.tracked_blendshapes
        .set(ArkitBlendshape::MouthPucker, UnitFloat::clamped(0.5));
    assert!((resolve_vrm_presets(&clean_f, &e_oh).oh - 0.175).abs() < 1e-4);

    let mut e_aa = ExpressionState::default();
    e_aa.tracked_blendshapes
        .set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.5));
    e_aa.tracked_blendshapes
        .set(ArkitBlendshape::MouthStretchLeft, UnitFloat::clamped(0.5));
    e_aa.tracked_blendshapes
        .set(ArkitBlendshape::MouthStretchRight, UnitFloat::clamped(0.5));
    assert!((resolve_vrm_presets(&clean_f, &e_aa).aa - 0.4).abs() < 1e-4);
}
