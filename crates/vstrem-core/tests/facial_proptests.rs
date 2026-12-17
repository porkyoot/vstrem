//! Unit and `proptest` algebraic invariants for `vstrem_core::facial` (VRCFT v2, ocular dynamics, resolver).

use proptest::prelude::*;
use vstrem_core::facial::{
    EnvelopeTau, apply_vrcft_param, asymmetric_envelope, clamp_vergence, classify_rig_capability,
    resolve_vrm_presets, snap_unit_weight, split_eyelid_range, split_signed_axis,
    tick_ocular_dynamics,
};
use vstrem_core::reduce;
use vstrem_domain::{
    AppEvent, AppState, ArkitBlendshape, DeltaTime, DomainError, EmotionPreset,
    FacialRigCapability, TrackingProfile, TrackingProtocol, UnitFloat, VrcftParam,
};

#[test]
fn classifies_standard_arkit_and_unified_expression_rig_tiers() {
    assert_eq!(
        classify_rig_capability(["aa", "blink"]),
        FacialRigCapability::StandardVrmPresets
    );
    assert_eq!(
        classify_rig_capability([
            "JawOpen",
            "MouthSmileLeft",
            "MouthFunnel",
            "MouthPucker",
            "BrowInnerUp",
        ]),
        FacialRigCapability::PerfectSyncArkit52
    );
    assert_eq!(
        classify_rig_capability(["EyeLidLeft", "TongueRoll"]),
        FacialRigCapability::UnifiedExpressions
    );
}

#[test]
fn vrcft_eyelid_boundaries_and_signed_axes_decode_cleanly() {
    assert_eq!(split_eyelid_range(0.0), (UnitFloat::ONE, UnitFloat::ZERO));
    assert_eq!(split_eyelid_range(0.8), (UnitFloat::ZERO, UnitFloat::ZERO));
    assert_eq!(split_eyelid_range(1.0), (UnitFloat::ZERO, UnitFloat::ONE));
    let (mid_b, mid_w) = split_eyelid_range(0.4);
    assert!((mid_b.get() - 0.5).abs() < 1e-5 && mid_w == UnitFloat::ZERO);
    let (hi_b, hi_w) = split_eyelid_range(0.9);
    assert!(hi_b == UnitFloat::ZERO && (hi_w.get() - 0.5).abs() < 1e-5);
    assert_eq!(
        split_eyelid_range(f32::NAN),
        (UnitFloat::ZERO, UnitFloat::ZERO)
    );
    let (neg, pos) = split_signed_axis(-0.75);
    assert!((neg.get() - 0.75).abs() < 1e-5 && pos == UnitFloat::ZERO);
    let (neg2, pos2) = split_signed_axis(0.6);
    assert!(neg2 == UnitFloat::ZERO && (pos2.get() - 0.6).abs() < 1e-5);
}

#[test]
fn vrcft_jaw_x_and_mouth_closed_bilabial_occlusion() {
    let mut state = AppState::default();
    apply_vrcft_param(
        &mut state.facial,
        &mut state.expression,
        VrcftParam::JawX,
        -0.75,
    );
    assert_eq!(state.facial.protocol, TrackingProtocol::VrcftV2);
    assert!(
        (state
            .expression
            .blendshapes
            .get(&ArkitBlendshape::JawLeft)
            .copied()
            .unwrap_or(UnitFloat::ZERO)
            .get()
            - 0.75)
            .abs()
            < 1e-5
    );
    assert_eq!(
        state.expression.blendshapes.get(&ArkitBlendshape::JawRight),
        Some(&UnitFloat::ZERO)
    );
    apply_vrcft_param(
        &mut state.facial,
        &mut state.expression,
        VrcftParam::JawOpen,
        0.8,
    );
    assert!(resolve_vrm_presets(&state.facial, &state.expression).aa > 0.7);
    apply_vrcft_param(
        &mut state.facial,
        &mut state.expression,
        VrcftParam::MouthClosed,
        0.9,
    );
    assert!(resolve_vrm_presets(&state.facial, &state.expression).aa < 0.1);
}

#[test]
fn vrm_visemes_distinguish_aa_ou_ee_and_snap_extremes_cleanly() {
    let facial = vstrem_domain::UnifiedFacialState::default();

    let mut expr_aa = vstrem_domain::ExpressionState::default();
    expr_aa
        .blendshapes
        .insert(ArkitBlendshape::JawOpen, UnitFloat::ONE);
    let res_aa = resolve_vrm_presets(&facial, &expr_aa);
    assert!(res_aa.aa > res_aa.ou && res_aa.aa > res_aa.ee);

    let mut expr_ou = vstrem_domain::ExpressionState::default();
    expr_ou
        .blendshapes
        .insert(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.5));
    expr_ou
        .blendshapes
        .insert(ArkitBlendshape::MouthPucker, UnitFloat::ONE);
    let res_ou = resolve_vrm_presets(&facial, &expr_ou);
    assert!(res_ou.ou > res_ou.aa && res_ou.ou > res_ou.ee);

    let mut expr_ee = vstrem_domain::ExpressionState::default();
    expr_ee
        .blendshapes
        .insert(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.5));
    expr_ee
        .blendshapes
        .insert(ArkitBlendshape::MouthStretchLeft, UnitFloat::ONE);
    expr_ee
        .blendshapes
        .insert(ArkitBlendshape::MouthStretchRight, UnitFloat::ONE);
    let res_ee = resolve_vrm_presets(&facial, &expr_ee);
    assert!(res_ee.ee > res_ee.ou);

    // Snap-to-extremes: <= 0.08 -> 0.0, >= 0.88 -> 1.0, smooth linear mid-range.
    assert_eq!(snap_unit_weight(0.05, 0.08, 0.88), UnitFloat::ZERO);
    assert_eq!(snap_unit_weight(0.90, 0.08, 0.88), UnitFloat::ONE);
    assert!((snap_unit_weight(0.48, 0.08, 0.88).get() - 0.5).abs() < 1e-5);
}

#[test]
fn ocular_dynamics_couples_eyelids_duchenne_and_hands_over_saccades() -> Result<(), DomainError> {
    let mut state = AppState::default();
    // Downward gaze lowers upper eyelids via palpebral fissure coupling.
    (state, _) = reduce(
        &state,
        AppEvent::SetVrcftParam {
            param: VrcftParam::EyeY,
            value: -1.0,
        },
    );
    (state, _) = reduce(
        &state,
        AppEvent::SetVrcftParam {
            param: VrcftParam::MouthSmileLeft,
            value: 0.8,
        },
    );
    (state, _) = reduce(&state, AppEvent::Tick(DeltaTime::new(0.05)?));
    assert!(state.facial.env_blink_left.get() >= 0.25);
    assert!(state.facial.env_blink_left.get() <= 1.0);
    assert!(
        state
            .expression
            .blendshapes
            .get(&ArkitBlendshape::CheekSquintLeft)
            .copied()
            .unwrap_or(UnitFloat::ZERO)
            .get()
            >= 0.35
    );
    // Live gaze suppresses procedural saccades.
    assert!((state.facial.saccade_offset_x).abs() < f32::EPSILON);

    // After >1000ms of gaze silence, procedural micro-saccades resume deterministically.
    tick_ocular_dynamics(&mut state, 1_100);
    tick_ocular_dynamics(&mut state, 900);
    assert!(state.facial.saccade_offset_x.abs() > 0.0 || state.facial.saccade_offset_y.abs() > 0.0);
    Ok(())
}

proptest! {
    #[test]
    fn no_explosion_invariant_on_arbitrary_vrcft_inputs_and_dt(
        jaw in 0.0_f32..1.5_f32,
        pucker in 0.0_f32..1.5_f32,
        funnel in 0.0_f32..1.5_f32,
        stretch in 0.0_f32..1.5_f32,
        smile in 0.0_f32..1.5_f32,
        closed in 0.0_f32..1.5_f32,
        eyelid in -0.5_f32..1.5_f32,
        eye_y in -1.5_f32..1.5_f32,
        dt_ms in 0_u32..60_000_u32,
    ) {
        let mut state = AppState::default();
        state.expression.emotion = EmotionPreset::Happy;
        state.expression.current_emotion_weight = UnitFloat::ONE;
        apply_vrcft_param(&mut state.facial, &mut state.expression, VrcftParam::JawOpen, jaw);
        apply_vrcft_param(&mut state.facial, &mut state.expression, VrcftParam::LipPucker, pucker);
        apply_vrcft_param(&mut state.facial, &mut state.expression, VrcftParam::LipFunnel, funnel);
        apply_vrcft_param(&mut state.facial, &mut state.expression, VrcftParam::MouthStretchLeft, stretch);
        apply_vrcft_param(&mut state.facial, &mut state.expression, VrcftParam::MouthSmileLeft, smile);
        apply_vrcft_param(&mut state.facial, &mut state.expression, VrcftParam::MouthClosed, closed);
        apply_vrcft_param(&mut state.facial, &mut state.expression, VrcftParam::EyeLidLeft, eyelid);
        apply_vrcft_param(&mut state.facial, &mut state.expression, VrcftParam::EyeY, eye_y);

        tick_ocular_dynamics(&mut state, dt_ms);
        let res = resolve_vrm_presets(&state.facial, &state.expression);
        let vowel_sum = res.aa + res.ih + res.ou + res.ee + res.oh;
        prop_assert!(vowel_sum.is_finite() && vowel_sum <= 1.0 + 1e-5);
        prop_assert!(res.blink_left.is_finite() && (0.0..=1.0).contains(&res.blink_left));
        prop_assert!(res.blink_right.is_finite() && (0.0..=1.0).contains(&res.blink_right));
    }

    #[test]
    fn vergence_safety_invariant_prevents_outward_eye_divergence(
        left_yaw in -1.0_f32..1.0_f32,
        right_yaw in -1.0_f32..1.0_f32,
    ) {
        let (lx, rx) = clamp_vergence(left_yaw, right_yaw);
        prop_assert!(lx.is_finite() && rx.is_finite());
        prop_assert!(rx - lx <= 0.02 + 1e-5);
    }

    #[test]
    fn asymmetric_envelope_attacks_strictly_faster_than_release(
        attack_ms in 5.0_f32..30.0_f32,
        release_delta in 20.0_f32..100.0_f32,
    ) {
        let tau = EnvelopeTau {
            attack_ms,
            release_ms: attack_ms + release_delta,
        };
        let mut up = 0.0_f32;
        let mut up_steps = 0_u32;
        while up < 0.9 && up_steps < 500 {
            up = asymmetric_envelope(up, 1.0, 5, tau);
            up_steps += 1;
        }
        let mut down = 1.0_f32;
        let mut down_steps = 0_u32;
        while down > 0.1 && down_steps < 500 {
            down = asymmetric_envelope(down, 0.0, 5, tau);
            down_steps += 1;
        }
        prop_assert!(up_steps < down_steps);
        let mut state = AppState::default();
        state.facial.profile = TrackingProfile::Raw;
        tick_ocular_dynamics(&mut state, 16);
        prop_assert!(state.motion.left_eye_rotation.is_normalized());
    }
}
