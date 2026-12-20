//! Pure tracked face frame & live tracking tuning types shared across tracking, IPC/OSC, and core.

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

use super::arkit::ArkitBlendshape;
use super::primitives::UnitFloat;
use super::vrm::HumanoidBone;

/// Selectable OSC input channel group (`screen-03`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OscChannel {
    /// 6DoF body / head / neck / root pose channel.
    Body,
    /// Finger / hand tracking channel.
    Hands,
    /// Facial blendshape / VRCFT v2 channel.
    Face,
}

/// Bitmask of enabled OSC tracking channel groups (`Body`, `Hands`, `Face`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OscChannelMask(u8);

impl OscChannelMask {
    /// All OSC channels enabled (`Body | Hands | Face`).
    pub const ALL: Self = Self(0b111);

    const fn bit(channel: OscChannel) -> u8 {
        match channel {
            OscChannel::Body => 0b001,
            OscChannel::Hands => 0b010,
            OscChannel::Face => 0b100,
        }
    }

    /// Returns `true` when `channel` is enabled in this mask.
    #[must_use]
    pub const fn is_enabled(self, channel: OscChannel) -> bool {
        (self.0 & Self::bit(channel)) != 0
    }

    /// Returns a new mask with `channel` toggled on or off.
    #[must_use]
    pub const fn toggle(self, channel: OscChannel) -> Self {
        Self(self.0 ^ Self::bit(channel))
    }
}

impl Default for OscChannelMask {
    fn default() -> Self {
        Self::ALL
    }
}

/// Active eye-gaze control mode (`screen-07`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum GazeMode {
    /// Eye gaze driven by camera / OSC tracking input.
    #[default]
    Camera,
    /// Eye gaze follows the normalized desktop cursor position.
    Cursor,
    /// Procedural physiological micro-saccades.
    MicroSaccades,
}

impl GazeMode {
    /// Returns the segmented control index (`0..=2`).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Camera => 0,
            Self::Cursor => 1,
            Self::MicroSaccades => 2,
        }
    }
}

/// Pure tracking, gaze, expression-spring, and bone-offset tuning parameters (`screens 03, 04, 07, 08`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrackingTuning {
    /// Active OSC channel filter mask (`Body`, `Hands`, `Face`).
    pub osc_channels: OscChannelMask,
    /// Kalman / 1-Euro smoothing intensity in `[0.0, 1.0]` (`screen-03`).
    pub kalman_smoothing: UnitFloat,
    /// Active eye-gaze tracking mode (`screen-07`).
    pub gaze_mode: GazeMode,
    /// Expression transition spring stiffness in `[60.0, 800.0]` (`screen-08`).
    pub transition_stiffness: f32,
    /// Expression transition spring damping ratio in `[0.2, 1.8]` (`screen-08`).
    pub transition_damping: f32,
    /// Currently selected humanoid bone in the offset editor (`screen-04`).
    pub selected_bone: HumanoidBone,
    /// Whether bone offset edits mirror symmetrically across `L <-> R` (`screen-04`).
    pub bone_mirror_symmetry: bool,
    /// Whether the `screen-08` expression transition test loop is active.
    pub transition_loop_active: bool,
    /// Monotonic elapsed phase in seconds for the `screen-08` transition test loop.
    pub transition_loop_phase_s: f32,
    /// World-space 3D ocular convergence reticle target (`screen-07`).
    pub gaze_target: Vec3,
}

impl Default for TrackingTuning {
    fn default() -> Self {
        Self {
            osc_channels: OscChannelMask::ALL,
            kalman_smoothing: UnitFloat::clamped(0.35),
            gaze_mode: GazeMode::Camera,
            transition_stiffness: 380.0,
            transition_damping: 0.85,
            selected_bone: HumanoidBone::LeftUpperArm,
            bone_mirror_symmetry: true,
            transition_loop_active: false,
            transition_loop_phase_s: 0.0,
            gaze_target: Vec3::new(0.0, 1.45, 0.85),
        }
    }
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

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};

    use super::super::arkit::ArkitBlendshape;
    use super::super::primitives::UnitFloat;
    use super::super::vrm::HumanoidBone;
    use super::{
        GazeMode, OscChannel, OscChannelMask, TrackedFaceFrame, TrackingTuning, blendshape_index,
    };

    #[test]
    fn osc_channel_mask_gaze_mode_and_tuning_defaults_behave_deterministically() {
        let mask = OscChannelMask::default();
        assert!(mask.is_enabled(OscChannel::Body));
        assert!(mask.is_enabled(OscChannel::Hands));
        assert!(mask.is_enabled(OscChannel::Face));
        let no_body = mask.toggle(OscChannel::Body);
        assert!(!no_body.is_enabled(OscChannel::Body));
        assert!(no_body.is_enabled(OscChannel::Hands));
        assert!(no_body.is_enabled(OscChannel::Face));
        assert_eq!(no_body.toggle(OscChannel::Body), OscChannelMask::ALL);
        let no_hands = mask.toggle(OscChannel::Hands);
        assert!(!no_hands.is_enabled(OscChannel::Hands));
        let no_face = mask.toggle(OscChannel::Face);
        assert!(!no_face.is_enabled(OscChannel::Face));

        assert_eq!(GazeMode::Camera.index(), 0);
        assert_eq!(GazeMode::Cursor.index(), 1);
        assert_eq!(GazeMode::MicroSaccades.index(), 2);

        let tuning = TrackingTuning::default();
        assert_eq!(tuning.selected_bone, HumanoidBone::LeftUpperArm);
        assert!(tuning.bone_mirror_symmetry);
        assert!(!tuning.transition_loop_active);
        assert!((tuning.kalman_smoothing.get() - 0.35).abs() < 1e-6);
    }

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
