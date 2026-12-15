//! Pure peripheral rig solver: radial deadzone, hand/finger IK targets, and mode auto-switching.

use glam::{Vec2, Vec3};
use vstrem_domain::{
    GamepadSnapshot, HandIkTargets, KeyboardZone, MouseZone, PeripheralMode, PeripheralRigState,
    UnitFloat,
};

const HANDS_FREE_TIMEOUT_S: f32 = 3.0;

/// Applies a smooth radial deadzone to a 2D thumbstick vector in `[-1.0, 1.0]^2`.
#[must_use]
pub fn apply_radial_deadzone(stick: Vec2, deadzone: f32) -> Vec2 {
    if !stick.is_finite() {
        return Vec2::ZERO;
    }
    let dz = deadzone.clamp(0.0, 0.95);
    let len = stick.length();
    if len <= dz {
        return Vec2::ZERO;
    }
    let rescaled = ((len.min(1.0) - dz) / (1.0 - dz)).clamp(0.0, 1.0);
    stick.normalize_or_zero() * rescaled
}

fn gamepad_is_active(gp: GamepadSnapshot) -> bool {
    gp.left_stick.length_squared() > 0.0
        || gp.right_stick.length_squared() > 0.0
        || gp.left_trigger.get() > 0.0
        || gp.right_trigger.get() > 0.0
        || gp.buttons_mask != 0
}

fn keyboard_mouse_is_active(rig: &PeripheralRigState) -> bool {
    rig.active_keyboard_zone.is_some()
        || rig.mouse_zone != MouseZone::Idle
        || rig.mouse_position.length_squared() > 1e-4
}

const fn keyboard_hand_offset(zone: Option<KeyboardZone>) -> Vec3 {
    match zone {
        Some(KeyboardZone::LeftCluster) => Vec3::new(-0.18, 0.0, 0.12),
        Some(KeyboardZone::CenterCluster) => Vec3::new(-0.04, 0.0, 0.12),
        Some(KeyboardZone::RightCluster) => Vec3::new(0.08, 0.0, 0.12),
        Some(KeyboardZone::Spacebar) => Vec3::new(-0.06, -0.02, 0.16),
        Some(KeyboardZone::FunctionRow) => Vec3::new(-0.10, 0.02, 0.06),
        None => Vec3::new(-0.15, -0.03, 0.10),
    }
}

fn compute_ik_targets(rig: &PeripheralRigState) -> HandIkTargets {
    match rig.mode {
        PeripheralMode::HandsFree => HandIkTargets::default(),
        PeripheralMode::Gamepad => {
            let gp = rig.gamepad;
            HandIkTargets {
                left_hand: Vec3::new(
                    gp.left_stick.x.mul_add(0.05, -0.12),
                    gp.left_stick.y * 0.04,
                    0.18,
                ),
                right_hand: Vec3::new(
                    gp.right_stick.x.mul_add(0.05, 0.12),
                    gp.right_stick.y * 0.04,
                    0.18,
                ),
                left_finger_curl: gp.left_trigger,
                right_finger_curl: gp.right_trigger,
            }
        }
        PeripheralMode::KeyboardMouse => {
            let right_curl = match rig.mouse_zone {
                MouseZone::LeftClick | MouseZone::RightClick => UnitFloat::clamped(0.75),
                MouseZone::Scroll => UnitFloat::clamped(0.45),
                MouseZone::Idle | MouseZone::Moving => UnitFloat::clamped(0.15),
            };
            let left_curl = if rig.active_keyboard_zone.is_some() {
                UnitFloat::clamped(0.55)
            } else {
                UnitFloat::clamped(0.1)
            };
            HandIkTargets {
                left_hand: keyboard_hand_offset(rig.active_keyboard_zone),
                right_hand: Vec3::new(
                    rig.mouse_position.x.mul_add(0.12, 0.22),
                    0.0,
                    rig.mouse_position.y.mul_add(0.10, 0.14),
                ),
                left_finger_curl: left_curl,
                right_finger_curl: right_curl,
            }
        }
    }
}

/// Applies a new peripheral snapshot, radial deadzone, auto-mode selection, and IK targets.
pub fn update_rig(rig: &mut PeripheralRigState, incoming: PeripheralRigState) {
    let dz = incoming.deadzone.get();
    let gp = GamepadSnapshot {
        left_stick: apply_radial_deadzone(incoming.gamepad.left_stick, dz),
        right_stick: apply_radial_deadzone(incoming.gamepad.right_stick, dz),
        left_trigger: incoming.gamepad.left_trigger,
        right_trigger: incoming.gamepad.right_trigger,
        buttons_mask: incoming.gamepad.buttons_mask,
    };
    let mouse_pos = if incoming.mouse_position.is_finite() {
        incoming.mouse_position.clamp(Vec2::NEG_ONE, Vec2::ONE)
    } else {
        Vec2::ZERO
    };

    rig.gamepad = gp;
    rig.active_keyboard_zone = incoming.active_keyboard_zone;
    rig.mouse_zone = incoming.mouse_zone;
    rig.mouse_position = mouse_pos;
    rig.deadzone = incoming.deadzone;

    if let Some(forced) = rig.mode_override {
        rig.mode = forced;
        rig.inactivity_s = 0.0;
    } else if gamepad_is_active(gp) {
        rig.mode = PeripheralMode::Gamepad;
        rig.inactivity_s = 0.0;
    } else if keyboard_mouse_is_active(rig) {
        rig.mode = PeripheralMode::KeyboardMouse;
        rig.inactivity_s = 0.0;
    }
    rig.ik_targets = compute_ik_targets(rig);
}

/// Overrides or restores automatic peripheral rig mode (`None` = automatic).
pub fn set_mode_override(rig: &mut PeripheralRigState, mode_override: Option<PeripheralMode>) {
    rig.mode_override = mode_override;
    if let Some(mode) = mode_override {
        rig.mode = mode;
        rig.inactivity_s = 0.0;
    }
    rig.ik_targets = compute_ik_targets(rig);
}

/// Advances peripheral inactivity timer and returns to `HandsFree` after timeout.
pub fn tick(rig: &mut PeripheralRigState, dt_s: f32) {
    if !dt_s.is_finite() || dt_s <= 0.0 || rig.mode_override.is_some() {
        return;
    }
    rig.inactivity_s = (rig.inactivity_s + dt_s.min(10.0)).min(60.0);
    if rig.inactivity_s >= HANDS_FREE_TIMEOUT_S && rig.mode != PeripheralMode::HandsFree {
        rig.mode = PeripheralMode::HandsFree;
        rig.ik_targets = HandIkTargets::default();
    }
}

#[cfg(test)]
mod tests {
    use glam::{Vec2, Vec3};
    use vstrem_domain::{KeyboardZone, PeripheralMode, PeripheralRigState};

    use super::{apply_radial_deadzone, keyboard_hand_offset, set_mode_override, tick, update_rig};

    #[test]
    fn deadzone_and_keyboard_zone_offsets_are_exact() {
        assert_eq!(apply_radial_deadzone(Vec2::new(0.1, 0.0), 0.15), Vec2::ZERO);
        let mid = apply_radial_deadzone(Vec2::new(0.6, 0.0), 0.2);
        assert!((mid.x - 0.5).abs() < 1e-5);
        assert_eq!(apply_radial_deadzone(Vec2::NAN, 0.15), Vec2::ZERO);

        assert_eq!(
            keyboard_hand_offset(Some(KeyboardZone::LeftCluster)),
            Vec3::new(-0.18, 0.0, 0.12)
        );
        assert_eq!(
            keyboard_hand_offset(Some(KeyboardZone::CenterCluster)),
            Vec3::new(-0.04, 0.0, 0.12)
        );
        assert_eq!(
            keyboard_hand_offset(Some(KeyboardZone::Spacebar)),
            Vec3::new(-0.06, -0.02, 0.16)
        );
        assert_eq!(
            keyboard_hand_offset(Some(KeyboardZone::FunctionRow)),
            Vec3::new(-0.10, 0.02, 0.06)
        );
        assert_eq!(keyboard_hand_offset(None), Vec3::new(-0.15, -0.03, 0.10));

        let mut rig = PeripheralRigState::default();
        set_mode_override(&mut rig, Some(PeripheralMode::Gamepad));
        assert_eq!(rig.mode, PeripheralMode::Gamepad);
        assert!((rig.ik_targets.left_hand.z - 0.18).abs() < 1e-5);
        tick(&mut rig, 5.0);
        assert_eq!(rig.mode, PeripheralMode::Gamepad);
        update_rig(&mut rig, PeripheralRigState::default());
        assert_eq!(rig.mode, PeripheralMode::Gamepad);
        set_mode_override(&mut rig, None);
        tick(&mut rig, 5.0);
        assert_eq!(rig.mode, PeripheralMode::HandsFree);
    }
}
