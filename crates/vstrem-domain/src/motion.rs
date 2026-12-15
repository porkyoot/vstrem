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

/// Pure 6DoF pose, breathing cycle, idle sway, and OSC tracking state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotionState {
    /// World-space avatar root translation in meters.
    pub root_position: Vec3,
    /// World-space avatar root orientation.
    pub root_rotation: Quat,
    /// Local head orientation quaternion (fused OSC + idle sway).
    pub head_rotation: Quat,
    /// Latest raw 6DoF OSC head orientation target.
    pub osc_head_target: Quat,
    /// Latest raw 6DoF OSC root position target.
    pub osc_root_target: Vec3,
    /// Latest raw 6DoF OSC root rotation target.
    pub osc_root_rotation_target: Quat,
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
            osc_head_target: Quat::IDENTITY,
            osc_root_target: Vec3::ZERO,
            osc_root_rotation_target: Quat::IDENTITY,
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

    use super::{MotionState, OscStatus};

    #[test]
    fn default_motion_state_is_neutral_and_disconnected() {
        let state = MotionState::default();
        assert_eq!(state.root_position, Vec3::ZERO);
        assert_eq!(state.root_rotation, Quat::IDENTITY);
        assert_eq!(state.head_rotation, Quat::IDENTITY);
        assert!((state.breathing_amplitude.get() - 0.25).abs() < f32::EPSILON);
        assert!((state.breathing_rate_hz - 0.25).abs() < f32::EPSILON);
        assert_eq!(state.osc_status, OscStatus::Disconnected);
    }
}
