//! Analytical precision tests for `vstrem_core::facial` envelopes, VRCFT ingestion, and VRM resolver.

use vstrem_core::facial::{
    EnvelopeTau, apply_vrcft_param, asymmetric_envelope, resolve_vrm_presets, snap_unit_weight,
};
use vstrem_domain::{
    ArkitBlendshape, EmotionPreset, ExpressionState, SignedUnitFloat, TrackingProfile,
    UnifiedFacialState, UnitFloat, VrcftParam,
};

#[test]
fn envelope_and_snap_match_exact_analytical_values() {
    let tau = EnvelopeTau {
        attack_ms: 20.0,
        release_ms: 80.0,
    };
    let expected = (0.8_f32 - 0.2).mul_add(1.0 - (-10.0_f32 / 20.0).exp(), 0.2);
    assert!((asymmetric_envelope(0.2, 0.8, 10, tau) - expected).abs() < 1e-5);
    let nan_tau = EnvelopeTau {
        attack_ms: f32::NAN,
        release_ms: 20.0,
    };
    assert!((asymmetric_envelope(0.2, 0.8, 10, nan_tau) - 0.8).abs() < 1e-6);
    assert!((snap_unit_weight(0.425, 0.4, 0.3).get() - 0.5).abs() < 1e-4);
}

#[test]
fn vrcft_ingests_every_eye_cheek_lip_and_tongue_variant() {
    let mut facial = UnifiedFacialState::default();
    let mut expr = ExpressionState::default();
    for (param, val) in [
        (VrcftParam::EyeLidLeft, 0.4),
        (VrcftParam::EyeLidRight, 0.9),
        (VrcftParam::EyeDilation, 0.8),
        (VrcftParam::EyeLeftX, -0.4),
        (VrcftParam::EyeRightX, 0.6),
        (VrcftParam::EyeLeftY, 0.3),
        (VrcftParam::EyeRightY, -0.5),
        (VrcftParam::MouthX, 0.4),
        (VrcftParam::MouthUpperUp, 0.5),
        (VrcftParam::MouthLowerDown, 0.6),
        (VrcftParam::CheekSuckLeft, 0.2),
        (VrcftParam::CheekSuckRight, 0.3),
        (VrcftParam::LipSuckLower, 0.7),
        (VrcftParam::TongueX, -0.6),
        (VrcftParam::TongueY, 0.5),
        (VrcftParam::TongueCurlUp, 0.85),
    ] {
        apply_vrcft_param(&mut facial, &mut expr, param, val);
    }
    assert!(
        (expr
            .tracked_blendshapes
            .get(ArkitBlendshape::EyeBlinkLeft)
            .get()
            - 0.5)
            .abs()
            < 1e-5
    );
    assert!(
        (expr
            .tracked_blendshapes
            .get(ArkitBlendshape::EyeWideRight)
            .get()
            - 0.5)
            .abs()
            < 1e-5
    );
    assert!((facial.eye_dilation.get() - 0.8).abs() < 1e-5);
    assert!((facial.eye_left_x.get() - (-0.4)).abs() < 1e-5);
    assert!((facial.tongue_curl_up.get() - 0.85).abs() < 1e-5);
}

#[test]
fn vrcft_ingests_eye_right_cheek_suck_and_tongue_xy() {
    let mut facial = UnifiedFacialState::default();
    let mut expr = ExpressionState::default();
    for (param, val) in [
        (VrcftParam::EyeRightX, 0.6),
        (VrcftParam::CheekSuckLeft, 0.2),
        (VrcftParam::CheekSuckRight, 0.3),
        (VrcftParam::LipSuckLower, 0.7),
        (VrcftParam::TongueX, -0.6),
        (VrcftParam::TongueY, 0.5),
    ] {
        apply_vrcft_param(&mut facial, &mut expr, param, val);
    }
    assert!((facial.eye_right_x.get() - 0.6).abs() < 1e-5);
    assert!((facial.cheek_suck_left.get() - 0.2).abs() < 1e-5);
    assert!((facial.cheek_suck_right.get() - 0.3).abs() < 1e-5);
    assert!((facial.lip_suck_lower.get() - 0.7).abs() < 1e-5);
    assert!((facial.tongue_x.get() - (-0.6)).abs() < 1e-5);
    assert!((facial.tongue_y.get() - 0.5).abs() < 1e-5);
}

#[test]
fn resolver_exact_vowels_blinks_and_look_directions_in_lifelike_and_raw() {
    let mut facial = UnifiedFacialState {
        eye_left_x: SignedUnitFloat::clamped(-0.5),
        eye_right_x: SignedUnitFloat::clamped(-0.5),
        eye_left_y: SignedUnitFloat::clamped(-0.4),
        eye_right_y: SignedUnitFloat::clamped(-0.4),
        env_blink_left: UnitFloat::clamped(0.05),
        env_blink_right: UnitFloat::clamped(0.05),
        env_mouth_closed: UnitFloat::clamped(0.5),
        mouth_closed: UnitFloat::clamped(0.0),
        ..UnifiedFacialState::default()
    };
    let mut expr = ExpressionState {
        emotion: EmotionPreset::Happy,
        current_emotion_weight: UnitFloat::clamped(0.4),
        ..ExpressionState::default()
    };
    for (shape, w) in [
        (ArkitBlendshape::JawOpen, 0.6),
        (ArkitBlendshape::MouthFunnel, 0.4),
        (ArkitBlendshape::MouthPucker, 0.2),
        (ArkitBlendshape::MouthStretchLeft, 0.4),
        (ArkitBlendshape::MouthStretchRight, 0.4),
        (ArkitBlendshape::MouthSmileLeft, 0.5),
        (ArkitBlendshape::MouthSmileRight, 0.5),
        (ArkitBlendshape::EyeBlinkLeft, 0.8),
        (ArkitBlendshape::EyeBlinkRight, 0.8),
    ] {
        expr.tracked_blendshapes.set(shape, UnitFloat::clamped(w));
    }

    let life = resolve_vrm_presets(&facial, &expr);
    assert!((life.look_left - 0.5).abs() < 1e-5 && (life.look_down - 0.4).abs() < 1e-5);
    assert!((life.blink_left - 0.2).abs() < 1e-5 && (life.blink_right - 0.2).abs() < 1e-5);
    assert!(life.oh > 0.08 && life.ou > 0.2 && life.ee > 0.15 && life.ih > 0.15 && life.aa > 0.15);

    facial.profile = TrackingProfile::Raw;
    let raw = resolve_vrm_presets(&facial, &expr);
    assert!((raw.blink_left - 0.74).abs() < 1e-4 && (raw.blink_right - 0.74).abs() < 1e-4);
    assert!(raw.aa > life.aa);
}
