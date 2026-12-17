//! Pure 52 `ARKit` blendshape deadzone/gain curve mapping and eye-gaze bone extraction.

use glam::{EulerRot, Quat, Vec3};
use vstrem_domain::{ArkitBlendshape, UnitFloat};

/// Deadzone threshold and linear sensitivity gain curve for raw `ARKit` blendshape scores.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendshapeCurve {
    /// Minimum raw activation threshold in `[0.0, 0.95]` below which output is `0.0`.
    pub threshold: f32,
    /// Linear sensitivity multiplier applied above `threshold`.
    pub sensitivity: f32,
}

impl Default for BlendshapeCurve {
    fn default() -> Self {
        Self {
            threshold: 0.02,
            sensitivity: 1.0,
        }
    }
}

impl BlendshapeCurve {
    /// Maps a single raw model score through the deadzone/gain curve into `[0.0, 1.0]`.
    #[must_use]
    pub fn apply(&self, raw: f32) -> UnitFloat {
        if !raw.is_finite() {
            return UnitFloat::ZERO;
        }
        let threshold = if self.threshold.is_finite() {
            self.threshold.clamp(0.0, 0.95)
        } else {
            0.0
        };
        let sensitivity = if self.sensitivity.is_finite() {
            self.sensitivity.clamp(0.0, 10.0)
        } else {
            1.0
        };
        if raw <= threshold {
            return UnitFloat::ZERO;
        }
        let rescaled = (raw - threshold) / (1.0 - threshold);
        UnitFloat::clamped(rescaled * sensitivity)
    }
}

/// Extracted local `LeftEye` and `RightEye` VRM bone rotations from `ARKit` gaze blendshapes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EyeGazePose {
    /// Local `LeftEye` bone rotation quaternion.
    pub left_eye: Quat,
    /// Local `RightEye` bone rotation quaternion.
    pub right_eye: Quat,
}

/// Complete pure tracked face frame emitted by `TrackingPipeline` and consumed by the VMC encoder.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackedFaceFrame {
    /// Monotonic capture/processing timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Bounded calibrated head translation offset in meters.
    pub head_position: Vec3,
    /// Calibrated & filtered `Head` bone orientation quaternion.
    pub head_rotation: Quat,
    /// Calibrated & filtered `Neck` bone orientation quaternion.
    pub neck_rotation: Quat,
    /// Filtered `LeftEye` gaze bone rotation quaternion.
    pub left_eye_rotation: Quat,
    /// Filtered `RightEye` gaze bone rotation quaternion.
    pub right_eye_rotation: Quat,
    /// Filtered & curve-mapped weights for all 52 `ArkitBlendshape::ALL` variants.
    pub blendshapes: [UnitFloat; 52],
    /// Face detector / tracker confidence in `[0.0, 1.0]`.
    pub confidence: UnitFloat,
}

impl TrackedFaceFrame {
    /// Returns the weight of a specific [`ArkitBlendshape`] by canonical index.
    #[must_use]
    pub const fn blendshape(&self, shape: ArkitBlendshape) -> UnitFloat {
        self.blendshapes[blendshape_index(shape)]
    }
}

/// Returns the canonical `0..52` index matching [`ArkitBlendshape::ALL`].
#[must_use]
pub const fn blendshape_index(shape: ArkitBlendshape) -> usize {
    shape as usize
}

/// Maps all 52 raw `ARKit` model scores through `curve` into validated [`UnitFloat`] weights.
#[must_use]
pub fn map_blendshapes(raw_scores: &[f32; 52], curve: &BlendshapeCurve) -> [UnitFloat; 52] {
    let mut out = [UnitFloat::ZERO; 52];
    for (idx, &raw) in raw_scores.iter().enumerate() {
        out[idx] = curve.apply(raw);
    }
    out
}

/// Extracts `LeftEye` and `RightEye` gaze quaternions from `eyeLook{In,Out,Up,Down}{Left,Right}`.
#[must_use]
pub fn extract_eye_gaze(weights: &[UnitFloat; 52], max_angle_rad: f32) -> EyeGazePose {
    let limit = if max_angle_rad.is_finite() {
        max_angle_rad.clamp(0.0, 0.75)
    } else {
        0.35
    };
    let left_yaw = (weights[blendshape_index(ArkitBlendshape::EyeLookInLeft)].get()
        - weights[blendshape_index(ArkitBlendshape::EyeLookOutLeft)].get())
        * limit;
    let left_pitch = (weights[blendshape_index(ArkitBlendshape::EyeLookDownLeft)].get()
        - weights[blendshape_index(ArkitBlendshape::EyeLookUpLeft)].get())
        * limit;
    let right_yaw = (weights[blendshape_index(ArkitBlendshape::EyeLookOutRight)].get()
        - weights[blendshape_index(ArkitBlendshape::EyeLookInRight)].get())
        * limit;
    let right_pitch = (weights[blendshape_index(ArkitBlendshape::EyeLookDownRight)].get()
        - weights[blendshape_index(ArkitBlendshape::EyeLookUpRight)].get())
        * limit;

    EyeGazePose {
        left_eye: Quat::from_euler(EulerRot::YXZ, left_yaw, left_pitch, 0.0).normalize(),
        right_eye: Quat::from_euler(EulerRot::YXZ, right_yaw, right_pitch, 0.0).normalize(),
    }
}

#[cfg(test)]
mod tests {
    use glam::{EulerRot, Quat, Vec3};
    use vstrem_domain::{ArkitBlendshape, UnitFloat};

    use super::{
        BlendshapeCurve, TrackedFaceFrame, blendshape_index, extract_eye_gaze, map_blendshapes,
    };

    #[test]
    fn curve_applies_deadzone_gain_and_sanitizes_non_finite() {
        let curve = BlendshapeCurve {
            threshold: 0.1,
            sensitivity: 1.5,
        };
        assert_eq!(curve.apply(f32::NAN), UnitFloat::ZERO);
        assert_eq!(curve.apply(0.05), UnitFloat::ZERO);
        assert_eq!(curve.apply(0.1), UnitFloat::ZERO);
        let mid = curve.apply(0.55).get();
        assert!((mid - 0.75).abs() < 1e-5);
        assert_eq!(curve.apply(0.95), UnitFloat::ONE);

        let fallback = BlendshapeCurve {
            threshold: f32::NAN,
            sensitivity: f32::INFINITY,
        };
        assert!((fallback.apply(0.4).get() - 0.4).abs() < 1e-5);
    }

    #[test]
    fn maps_all_52_shapes_and_extracts_eye_gaze_direction() {
        let mut raw = [0.0_f32; 52];
        raw[blendshape_index(ArkitBlendshape::EyeLookInLeft)] = 0.8;
        raw[blendshape_index(ArkitBlendshape::EyeLookOutLeft)] = 0.2;
        raw[blendshape_index(ArkitBlendshape::EyeLookDownLeft)] = 0.5;
        raw[blendshape_index(ArkitBlendshape::EyeLookUpLeft)] = 0.1;
        raw[blendshape_index(ArkitBlendshape::EyeLookOutRight)] = 0.6;
        raw[blendshape_index(ArkitBlendshape::EyeLookInRight)] = 0.2;
        raw[blendshape_index(ArkitBlendshape::EyeLookDownRight)] = 0.1;
        raw[blendshape_index(ArkitBlendshape::EyeLookUpRight)] = 0.4;
        raw[blendshape_index(ArkitBlendshape::JawOpen)] = 0.7;

        let curve = BlendshapeCurve {
            threshold: 0.0,
            sensitivity: 1.0,
        };
        let mapped = map_blendshapes(&raw, &curve);
        let gaze = extract_eye_gaze(&mapped, 0.3);
        let (left_yaw, left_pitch, _) = gaze.left_eye.to_euler(EulerRot::YXZ);
        let (right_yaw, right_pitch, _) = gaze.right_eye.to_euler(EulerRot::YXZ);
        assert!((left_yaw - 0.18).abs() < 1e-4);
        assert!((left_pitch - 0.12).abs() < 1e-4);
        assert!((right_yaw - 0.12).abs() < 1e-4);
        assert!((right_pitch - (-0.09)).abs() < 1e-4);

        let frame = TrackedFaceFrame {
            timestamp_ms: 42,
            head_position: Vec3::ZERO,
            head_rotation: Quat::IDENTITY,
            neck_rotation: Quat::IDENTITY,
            left_eye_rotation: gaze.left_eye,
            right_eye_rotation: gaze.right_eye,
            blendshapes: mapped,
            confidence: UnitFloat::ONE,
        };
        assert!((frame.blendshape(ArkitBlendshape::JawOpen).get() - 0.7).abs() < 1e-5);
    }
}
