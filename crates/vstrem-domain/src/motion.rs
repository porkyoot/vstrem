//! 6DoF avatar pose, procedural breathing, and OSC tracking status state.

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

use super::primitives::UnitFloat;

/// Connection and activity state of the OSC tracking receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum OscStatus {
    /// OSC receiver is stopped or not bound.
    #[default]
    Disconnected,
    /// OSC UDP socket is bound and awaiting packets on `port`.
    Listening {
        /// Local UDP port number.
        port: u16,
    },
    /// OSC UDP socket is actively receiving tracking packets on `port`.
    Receiving {
        /// Local UDP port number.
        port: u16,
    },
}

const QUAT_EPS_SQ: f32 = 1.0 / 1_048_576.0;

fn sanitize_unit_quat(q: Quat) -> Quat {
    if q.is_finite() && q.length_squared() > QUAT_EPS_SQ {
        q.normalize()
    } else {
        Quat::IDENTITY
    }
}

/// Neutral pose calibration offset (reference inverse quaternion + reference position).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CalibrationOffset {
    /// Inverse of the captured neutral head orientation quaternion.
    pub inv_rotation: Quat,
    /// Captured neutral head/root position in meters.
    pub ref_position: Vec3,
}

impl Default for CalibrationOffset {
    fn default() -> Self {
        Self {
            inv_rotation: Quat::IDENTITY,
            ref_position: Vec3::ZERO,
        }
    }
}

impl CalibrationOffset {
    /// Captures a neutral calibration offset from the current raw pose so that
    /// `apply_rotation(raw_rotation) == Quat::IDENTITY` and `apply_position(raw_position) == Vec3::ZERO`.
    #[must_use]
    pub fn capture(raw_rotation: Quat, raw_position: Vec3) -> Self {
        let inv_rotation = sanitize_unit_quat(raw_rotation).inverse();
        let ref_position = if raw_position.is_finite() {
            raw_position
        } else {
            Vec3::ZERO
        };
        Self {
            inv_rotation,
            ref_position,
        }
    }

    /// Applies the inverse rotation offset to a raw tracking quaternion.
    #[must_use]
    pub fn apply_rotation(&self, raw_rotation: Quat) -> Quat {
        sanitize_unit_quat(self.inv_rotation * sanitize_unit_quat(raw_rotation))
    }

    /// Applies the reference translation offset to a raw tracking position.
    #[must_use]
    pub fn apply_position(&self, raw_position: Vec3) -> Vec3 {
        if raw_position.is_finite() {
            raw_position - self.ref_position
        } else {
            Vec3::ZERO
        }
    }
}

/// Pure 6DoF pose, breathing cycle, idle sway, and OSC tracking state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotionState {
    /// World-space avatar root translation in meters.
    pub root_position: Vec3,
    /// World-space avatar root orientation.
    pub root_rotation: Quat,
    /// Local head orientation quaternion (fused OSC + idle sway).
    pub head_rotation: Quat,
    /// Local neck orientation quaternion from 6DoF tracking.
    pub neck_rotation: Quat,
    /// Local left eye gaze rotation quaternion.
    pub left_eye_rotation: Quat,
    /// Local right eye gaze rotation quaternion.
    pub right_eye_rotation: Quat,
    /// Latest calibrated 6DoF OSC head orientation target.
    pub osc_head_target: Quat,
    /// Latest calibrated 6DoF OSC neck orientation target.
    pub osc_neck_target: Quat,
    /// Latest calibrated 6DoF OSC root position target.
    pub osc_root_target: Vec3,
    /// Latest calibrated 6DoF OSC root rotation target.
    pub osc_root_rotation_target: Quat,
    /// Latest uncalibrated raw OSC head quaternion (captured on `RecalibratePose`).
    pub raw_head_rotation: Quat,
    /// Latest uncalibrated raw OSC root position (captured on `RecalibratePose`).
    pub raw_root_position: Vec3,
    /// Active neutral pose calibration offset.
    pub calibration: CalibrationOffset,
    /// Current procedural breathing oscillator phase in radians.
    pub breathing_phase_rad: f32,
    /// Breathing chest expansion amplitude normalized to `[0.0, 1.0]`.
    pub breathing_amplitude: UnitFloat,
    /// Breathing cadence in cycles per second (Hz).
    pub breathing_rate_hz: f32,
    /// Current organic idle sway oscillator phase in radians.
    pub idle_phase_rad: f32,
    /// Elapsed seconds since the last OSC pose packet.
    pub osc_silence_s: f32,
    /// Seconds of OSC silence before smoothly decaying back to neutral.
    pub osc_timeout_s: f32,
    /// Current OSC tracking link status.
    pub osc_status: OscStatus,
}

impl Default for MotionState {
    fn default() -> Self {
        Self {
            root_position: Vec3::ZERO,
            root_rotation: Quat::IDENTITY,
            head_rotation: Quat::IDENTITY,
            neck_rotation: Quat::IDENTITY,
            left_eye_rotation: Quat::IDENTITY,
            right_eye_rotation: Quat::IDENTITY,
            osc_head_target: Quat::IDENTITY,
            osc_neck_target: Quat::IDENTITY,
            osc_root_target: Vec3::ZERO,
            osc_root_rotation_target: Quat::IDENTITY,
            raw_head_rotation: Quat::IDENTITY,
            raw_root_position: Vec3::ZERO,
            calibration: CalibrationOffset::default(),
            breathing_phase_rad: 0.0,
            breathing_amplitude: UnitFloat::clamped(0.25),
            breathing_rate_hz: 0.25,
            idle_phase_rad: 0.0,
            osc_silence_s: 0.0,
            osc_timeout_s: 1.5,
            osc_status: OscStatus::Disconnected,
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};

    use super::{CalibrationOffset, MotionState, OscStatus};

    #[test]
    fn default_motion_state_is_neutral_and_disconnected() {
        let state = MotionState::default();
        assert_eq!(state.root_position, Vec3::ZERO);
        assert_eq!(state.root_rotation, Quat::IDENTITY);
        assert_eq!(state.head_rotation, Quat::IDENTITY);
        assert_eq!(state.neck_rotation, Quat::IDENTITY);
        assert_eq!(state.left_eye_rotation, Quat::IDENTITY);
        assert_eq!(state.right_eye_rotation, Quat::IDENTITY);
        assert!((state.breathing_amplitude.get() - 0.25).abs() < f32::EPSILON);
        assert!((state.breathing_rate_hz - 0.25).abs() < f32::EPSILON);
        assert_eq!(state.osc_status, OscStatus::Disconnected);
    }

    #[test]
    fn calibration_offset_cancels_captured_pose_and_rejects_non_finite() {
        let raw_rot = Quat::from_rotation_y(0.45) * Quat::from_rotation_x(-0.2);
        let raw_pos = Vec3::new(0.12, -0.05, 0.3);
        let cal = CalibrationOffset::capture(raw_rot, raw_pos);

        let aligned_rot = cal.apply_rotation(raw_rot);
        assert!((aligned_rot.dot(Quat::IDENTITY).abs() - 1.0).abs() < 1e-5);
        assert!((cal.apply_position(raw_pos) - Vec3::ZERO).length() < 1e-5);
        assert!(
            (cal.apply_position(Vec3::new(0.32, -0.05, 0.3)) - Vec3::new(0.2, 0.0, 0.0)).length()
                < 1e-5
        );

        let other_rot = Quat::from_rotation_y(0.75) * Quat::from_rotation_x(-0.2);
        let delta = cal.apply_rotation(other_rot);
        assert!(delta.dot(Quat::IDENTITY).abs() < 0.995);

        let bad = CalibrationOffset::capture(
            Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0),
            Vec3::new(f32::INFINITY, 1.0, 0.0),
        );
        assert_eq!(bad.inv_rotation, Quat::IDENTITY);
        assert_eq!(bad.ref_position, Vec3::ZERO);
        assert_eq!(
            bad.apply_position(Vec3::new(f32::NAN, 0.0, 0.0)),
            Vec3::ZERO
        );
        assert_eq!(
            bad.apply_rotation(Quat::from_xyzw(1.0 / 1024.0, 0.0, 0.0, 0.0)),
            Quat::IDENTITY
        );
        let small_valid = bad.apply_rotation(Quat::from_xyzw(0.0, 0.5, 0.0, 0.5));
        assert!(small_valid.is_normalized());
        assert!(small_valid.y > 0.5);
    }
}
