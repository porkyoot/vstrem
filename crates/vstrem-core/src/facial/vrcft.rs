//! Pure `VRCFaceTracking` v2 (`Unified Expressions`) parameter ingestion into canonical state.

use vstrem_domain::{
    ArkitBlendshape, ExpressionState, SignedUnitFloat, TrackingProtocol, UnifiedFacialState,
    UnitFloat, VrcftParam,
};

use super::vrcft_map::DIRECT_ARKIT_MAP;
use crate::expression::set_blendshape;

const EYELID_NEUTRAL_POINT: f32 = 0.8;
const EYELID_WIDE_SPAN: f32 = 0.2;

/// Splits a VRCFT v2 combined `EyeLid` scalar (`[0..0.8]` closed-to-neutral, `(0.8..1.0]` wide)
/// into `(blink, eye_wide)` [`UnitFloat`] weights.
#[must_use]
pub fn split_eyelid_range(raw: f32) -> (UnitFloat, UnitFloat) {
    if !raw.is_finite() {
        return (UnitFloat::ZERO, UnitFloat::ZERO);
    }
    let v = raw.clamp(0.0, 1.0);
    if v <= EYELID_NEUTRAL_POINT {
        (
            UnitFloat::clamped(1.0 - (v / EYELID_NEUTRAL_POINT)),
            UnitFloat::ZERO,
        )
    } else if v >= 1.0 {
        (UnitFloat::ZERO, UnitFloat::ONE)
    } else {
        (
            UnitFloat::ZERO,
            UnitFloat::clamped((v - EYELID_NEUTRAL_POINT) / EYELID_WIDE_SPAN),
        )
    }
}

/// Splits a signed axis in `[-1.0, 1.0]` into `(negative_mag, positive_mag)` [`UnitFloat`] weights.
#[must_use]
pub fn split_signed_axis(raw: f32) -> (UnitFloat, UnitFloat) {
    if !raw.is_finite() {
        return (UnitFloat::ZERO, UnitFloat::ZERO);
    }
    let clamped = raw.clamp(-1.0, 1.0);
    (
        UnitFloat::clamped((-clamped).max(0.0)),
        UnitFloat::clamped(clamped.max(0.0)),
    )
}

/// Applies a single `VRCFaceTracking` v2 parameter update into [`UnifiedFacialState`] and [`ExpressionState`].
pub fn apply_vrcft_param(
    facial: &mut UnifiedFacialState,
    expr: &mut ExpressionState,
    param: VrcftParam,
    raw_value: f32,
) {
    if !raw_value.is_finite() {
        return;
    }
    facial.protocol = TrackingProtocol::VrcftV2;
    facial.packet_count = facial.packet_count.saturating_add(1);
    if let Some(&(_, shape)) = DIRECT_ARKIT_MAP.iter().find(|&&(p, _)| p == param) {
        set_blendshape(expr, shape, UnitFloat::clamped(raw_value));
        return;
    }
    if apply_gaze_or_lid(facial, expr, param, raw_value) {
        return;
    }
    apply_composite_or_tongue(facial, expr, param, raw_value);
}

fn apply_gaze_or_lid(
    facial: &mut UnifiedFacialState,
    expr: &mut ExpressionState,
    param: VrcftParam,
    raw: f32,
) -> bool {
    let signed = SignedUnitFloat::clamped(raw);
    match param {
        VrcftParam::EyeLidLeft => {
            let (blink, wide) = split_eyelid_range(raw);
            set_blendshape(expr, ArkitBlendshape::EyeBlinkLeft, blink);
            set_blendshape(expr, ArkitBlendshape::EyeWideLeft, wide);
        }
        VrcftParam::EyeLidRight => {
            let (blink, wide) = split_eyelid_range(raw);
            set_blendshape(expr, ArkitBlendshape::EyeBlinkRight, blink);
            set_blendshape(expr, ArkitBlendshape::EyeWideRight, wide);
        }
        VrcftParam::EyeDilation => facial.eye_dilation = UnitFloat::clamped(raw),
        VrcftParam::EyeLeftX => {
            facial.eye_left_x = signed;
            facial.gaze_silence_ms = 0;
            let (out_l, in_l) = split_signed_axis(raw);
            set_blendshape(expr, ArkitBlendshape::EyeLookOutLeft, out_l);
            set_blendshape(expr, ArkitBlendshape::EyeLookInLeft, in_l);
        }
        VrcftParam::EyeRightX => {
            facial.eye_right_x = signed;
            facial.gaze_silence_ms = 0;
            let (in_r, out_r) = split_signed_axis(raw);
            set_blendshape(expr, ArkitBlendshape::EyeLookInRight, in_r);
            set_blendshape(expr, ArkitBlendshape::EyeLookOutRight, out_r);
        }
        VrcftParam::EyeY | VrcftParam::EyeLeftY | VrcftParam::EyeRightY => {
            apply_vertical_gaze(facial, expr, param, raw);
        }
        _ => return false,
    }
    true
}

fn apply_vertical_gaze(
    facial: &mut UnifiedFacialState,
    expr: &mut ExpressionState,
    param: VrcftParam,
    raw: f32,
) {
    let signed = SignedUnitFloat::clamped(raw);
    let (down, up) = split_signed_axis(raw);
    facial.gaze_silence_ms = 0;
    if matches!(param, VrcftParam::EyeY | VrcftParam::EyeLeftY) {
        facial.eye_left_y = signed;
        set_blendshape(expr, ArkitBlendshape::EyeLookDownLeft, down);
        set_blendshape(expr, ArkitBlendshape::EyeLookUpLeft, up);
    }
    if matches!(param, VrcftParam::EyeY | VrcftParam::EyeRightY) {
        facial.eye_right_y = signed;
        set_blendshape(expr, ArkitBlendshape::EyeLookDownRight, down);
        set_blendshape(expr, ArkitBlendshape::EyeLookUpRight, up);
    }
}

fn apply_composite_or_tongue(
    facial: &mut UnifiedFacialState,
    expr: &mut ExpressionState,
    param: VrcftParam,
    raw: f32,
) {
    let unit = UnitFloat::clamped(raw);
    match param {
        VrcftParam::JawX => {
            let (left, right) = split_signed_axis(raw);
            set_blendshape(expr, ArkitBlendshape::JawLeft, left);
            set_blendshape(expr, ArkitBlendshape::JawRight, right);
        }
        VrcftParam::MouthX => {
            let (left, right) = split_signed_axis(raw);
            set_blendshape(expr, ArkitBlendshape::MouthLeft, left);
            set_blendshape(expr, ArkitBlendshape::MouthRight, right);
        }
        VrcftParam::MouthClosed => {
            facial.mouth_closed = unit;
            set_blendshape(expr, ArkitBlendshape::MouthClose, unit);
        }
        VrcftParam::MouthUpperUp => {
            set_blendshape(expr, ArkitBlendshape::MouthUpperUpLeft, unit);
            set_blendshape(expr, ArkitBlendshape::MouthUpperUpRight, unit);
        }
        VrcftParam::MouthLowerDown => {
            set_blendshape(expr, ArkitBlendshape::MouthLowerDownLeft, unit);
            set_blendshape(expr, ArkitBlendshape::MouthLowerDownRight, unit);
        }
        other => apply_suck_or_tongue(facial, expr, other, raw),
    }
}

fn apply_suck_or_tongue(
    facial: &mut UnifiedFacialState,
    expr: &mut ExpressionState,
    param: VrcftParam,
    raw: f32,
) {
    let unit = UnitFloat::clamped(raw);
    match param {
        VrcftParam::CheekSuckLeft => facial.cheek_suck_left = unit,
        VrcftParam::CheekSuckRight => facial.cheek_suck_right = unit,
        VrcftParam::LipSuckUpper => facial.lip_suck_upper = unit,
        VrcftParam::LipSuckLower => facial.lip_suck_lower = unit,
        VrcftParam::TongueOut => {
            facial.tongue_out = unit;
            set_blendshape(expr, ArkitBlendshape::TongueOut, unit);
        }
        VrcftParam::TongueX => facial.tongue_x = SignedUnitFloat::clamped(raw),
        VrcftParam::TongueY => facial.tongue_y = SignedUnitFloat::clamped(raw),
        VrcftParam::TongueRoll => facial.tongue_roll = unit,
        VrcftParam::TongueCurlUp => facial.tongue_curl_up = unit,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{ExpressionState, UnifiedFacialState, UnitFloat, VrcftParam};

    use super::{apply_vrcft_param, split_signed_axis};

    #[test]
    fn ignores_nan_and_updates_tongue_and_lip_suck_channels() {
        let mut facial = UnifiedFacialState::default();
        let mut expr = ExpressionState::default();
        apply_vrcft_param(&mut facial, &mut expr, VrcftParam::JawOpen, f32::NAN);
        assert_eq!(facial.packet_count, 0);
        assert_eq!(
            split_signed_axis(f32::NAN),
            (UnitFloat::ZERO, UnitFloat::ZERO)
        );

        apply_vrcft_param(&mut facial, &mut expr, VrcftParam::TongueOut, 0.7);
        apply_vrcft_param(&mut facial, &mut expr, VrcftParam::TongueRoll, 0.5);
        apply_vrcft_param(&mut facial, &mut expr, VrcftParam::LipSuckUpper, 0.4);
        assert!((facial.tongue_out.get() - 0.7).abs() < 1e-5);
        assert!((facial.tongue_roll.get() - 0.5).abs() < 1e-5);
        assert!((facial.lip_suck_upper.get() - 0.4).abs() < 1e-5);
    }
}
