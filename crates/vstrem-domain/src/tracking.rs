//! Pure tracked face frame & live tracking tuning types shared across tracking, IPC/OSC, and core.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::expression::EmotionPreset;
use super::primitives::UnitFloat;
use super::studio_modes::{BoneGizmoMode, ExpressionBlendMode, FaceCameraSource, OcularClamps};
pub use super::tracked_frame::{TrackedFaceFrame, blendshape_index};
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

/// Pure tracking, gaze, expression-spring, and bone-offset tuning parameters (`screens 03..08`).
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
    /// Active 3D bone gizmo manipulation mode (`screen-04`).
    #[serde(default)]
    pub bone_gizmo_mode: BoneGizmoMode,
    /// Selected `SpringBoneGroup` chip index (`0 = Hair`, `1 = Ears`, `2 = Cape` on `screen-05`).
    #[serde(default)]
    pub selected_spring_group: usize,
    /// Active face-tracking input source (`Webcam` vs `VMC` on `screen-06`).
    #[serde(default)]
    pub camera_source: FaceCameraSource,
    /// Global face-tracking sensitivity in `[0.0, 1.0]` (`screen-06`).
    #[serde(default = "default_sensitivity")]
    pub global_sensitivity: UnitFloat,
    /// Selected target emotion tile/chip on `screen-06` and `screen-08`.
    #[serde(default = "default_selected_emotion")]
    pub selected_emotion: EmotionPreset,
    /// Expression superposition blend mode on `screen-08`.
    #[serde(default)]
    pub blend_mode: ExpressionBlendMode,
    /// Expression mixer sensitivity on `screen-08`.
    #[serde(default = "default_mixer_sensitivity")]
    pub mixer_sensitivity: UnitFloat,
    /// Distinct ocular clamp rules (`BlinkLeft`, `BlinkRight`, `LookUpDown`) on `screen-07`.
    #[serde(default)]
    pub ocular_clamps: OcularClamps,
    /// Whether bone offset edits mirror symmetrically across `L <-> R` (`screen-04`).
    pub bone_mirror_symmetry: bool,
    /// Whether the `screen-08` expression transition test loop is active.
    pub transition_loop_active: bool,
    /// Monotonic elapsed phase in seconds for the `screen-08` transition test loop.
    pub transition_loop_phase_s: f32,
    /// World-space 3D ocular convergence reticle target (`screen-07`).
    pub gaze_target: Vec3,
}

const fn default_sensitivity() -> UnitFloat {
    UnitFloat::clamped(0.50)
}

const fn default_mixer_sensitivity() -> UnitFloat {
    UnitFloat::ONE
}

const fn default_selected_emotion() -> EmotionPreset {
    EmotionPreset::Surprised
}

impl TrackingTuning {
    /// Canonical compile-time default tuning across Studio screens `03..08`.
    pub const DEFAULT: Self = Self {
        osc_channels: OscChannelMask::ALL,
        kalman_smoothing: UnitFloat::clamped(0.35),
        gaze_mode: GazeMode::Camera,
        transition_stiffness: 380.0,
        transition_damping: 0.85,
        selected_bone: HumanoidBone::LeftUpperArm,
        bone_gizmo_mode: BoneGizmoMode::Rotate,
        selected_spring_group: 0,
        camera_source: FaceCameraSource::Webcam,
        global_sensitivity: default_sensitivity(),
        selected_emotion: default_selected_emotion(),
        blend_mode: ExpressionBlendMode::Additive,
        mixer_sensitivity: default_mixer_sensitivity(),
        ocular_clamps: OcularClamps::DEFAULT,
        bone_mirror_symmetry: true,
        transition_loop_active: false,
        transition_loop_phase_s: 0.0,
        gaze_target: Vec3::new(0.0, 1.45, 0.85),
    };
}

impl Default for TrackingTuning {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::super::vrm::HumanoidBone;
    use super::{GazeMode, OscChannel, OscChannelMask, TrackingTuning};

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
        assert!((tuning.global_sensitivity.get() - 0.50).abs() < 1e-6);
    }
}
