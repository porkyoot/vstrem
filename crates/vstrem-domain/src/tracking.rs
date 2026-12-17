//! Pure tracked face frame data structure shared across tracking, IPC/OSC, and core crates.

use glam::{Quat, Vec3};

use super::arkit::ArkitBlendshape;
use super::primitives::UnitFloat;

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

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};

    use super::super::arkit::ArkitBlendshape;
    use super::super::primitives::UnitFloat;
    use super::{TrackedFaceFrame, blendshape_index};

    #[test]
    fn blendshape_lookup_reads_canonical_slot() {
        let mut blendshapes = [UnitFloat::ZERO; 52];
        blendshapes[blendshape_index(ArkitBlendshape::JawOpen)] = UnitFloat::clamped(0.6);
        let frame = TrackedFaceFrame {
            timestamp_ms: 42,
            head_position: Vec3::ZERO,
            head_rotation: Quat::IDENTITY,
            neck_rotation: Quat::IDENTITY,
            left_eye_rotation: Quat::IDENTITY,
            right_eye_rotation: Quat::IDENTITY,
            blendshapes,
            confidence: UnitFloat::ONE,
        };
        assert!((frame.blendshape(ArkitBlendshape::JawOpen).get() - 0.6).abs() < f32::EPSILON);
        assert_eq!(
            frame.blendshape(ArkitBlendshape::EyeBlinkLeft),
            UnitFloat::ZERO
        );
    }
}
