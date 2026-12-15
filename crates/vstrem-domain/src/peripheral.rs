//! Peripheral rig state: gamepad axes, anonymized keyboard/mouse zones, and hand IK targets.

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use super::primitives::UnitFloat;

/// Active peripheral rig control mode selected automatically from recent input activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PeripheralMode {
    /// Avatar hands rest naturally in idle pose (no active peripheral input).
    #[default]
    HandsFree,
    /// Avatar holds and animates a virtual gamepad.
    Gamepad,
    /// Avatar animates hands over an anonymized keyboard and mouse desk rig.
    KeyboardMouse,
}

/// Computed hand and finger inverse-kinematics targets for the avatar rig.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct HandIkTargets {
    /// Left hand world-relative target offset in meters.
    pub left_hand: Vec3,
    /// Right hand world-relative target offset in meters.
    pub right_hand: Vec3,
    /// Left finger curl factor in `[0.0, 1.0]`.
    pub left_finger_curl: UnitFloat,
    /// Right finger curl factor in `[0.0, 1.0]`.
    pub right_finger_curl: UnitFloat,
}

/// Anonymized physical keyboard zone (never captures raw keystrokes or text).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyboardZone {
    /// Left hand cluster (WASD / modifiers).
    LeftCluster,
    /// Center typing cluster.
    CenterCluster,
    /// Right hand cluster (arrows / numpad / enter).
    RightCluster,
    /// Spacebar thumb zone.
    Spacebar,
    /// Top function key row.
    FunctionRow,
}

/// Anonymized mouse interaction zone for desk-hand animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MouseZone {
    /// Hand resting idle on mouse.
    #[default]
    Idle,
    /// Mouse moving across desk pad.
    Moving,
    /// Primary click gesture.
    LeftClick,
    /// Secondary click gesture.
    RightClick,
    /// Scroll wheel gesture.
    Scroll,
}

/// Normalized gamepad input snapshot mapped to avatar hand/arm rig.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct GamepadSnapshot {
    /// Left thumbstick vector in `[-1.0, 1.0]^2`.
    pub left_stick: Vec2,
    /// Right thumbstick vector in `[-1.0, 1.0]^2`.
    pub right_stick: Vec2,
    /// Left analog trigger in `[0.0, 1.0]`.
    pub left_trigger: UnitFloat,
    /// Right analog trigger in `[0.0, 1.0]`.
    pub right_trigger: UnitFloat,
    /// Bitmask of currently pressed gamepad buttons.
    pub buttons_mask: u32,
}

/// Pure peripheral input state driving avatar hands and desk props.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PeripheralRigState {
    /// Active automatic peripheral mode (`HandsFree`, `Gamepad`, or `KeyboardMouse`).
    pub mode: PeripheralMode,
    /// Optional manual rig mode override (`None` = automatic switching).
    pub mode_override: Option<PeripheralMode>,
    /// Latest normalized gamepad snapshot.
    pub gamepad: GamepadSnapshot,
    /// Currently active anonymized keyboard hand zone, if any.
    pub active_keyboard_zone: Option<KeyboardZone>,
    /// Currently active anonymized mouse interaction zone.
    pub mouse_zone: MouseZone,
    /// Normalized mouse position in `[-1.0, 1.0]^2`.
    pub mouse_position: Vec2,
    /// Radial deadzone radius for gamepad thumbsticks in `[0.0, 1.0]`.
    pub deadzone: UnitFloat,
    /// Computed hand and finger IK targets.
    pub ik_targets: HandIkTargets,
    /// Elapsed seconds of peripheral inactivity before returning to `HandsFree`.
    pub inactivity_s: f32,
}

impl Default for PeripheralRigState {
    fn default() -> Self {
        Self {
            mode: PeripheralMode::HandsFree,
            mode_override: None,
            gamepad: GamepadSnapshot::default(),
            active_keyboard_zone: None,
            mouse_zone: MouseZone::Idle,
            mouse_position: Vec2::ZERO,
            deadzone: UnitFloat::clamped(0.15),
            ik_targets: HandIkTargets::default(),
            inactivity_s: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::{MouseZone, PeripheralRigState};

    #[test]
    fn default_peripheral_rig_is_idle_and_centered() {
        let rig = PeripheralRigState::default();
        assert_eq!(rig.gamepad.left_stick, Vec2::ZERO);
        assert_eq!(rig.gamepad.right_stick, Vec2::ZERO);
        assert_eq!(rig.gamepad.buttons_mask, 0);
        assert!(rig.active_keyboard_zone.is_none());
        assert_eq!(rig.mouse_zone, MouseZone::Idle);
    }
}
