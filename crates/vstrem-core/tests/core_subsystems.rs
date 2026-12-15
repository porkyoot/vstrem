//! Focused subsystem unit tests for `camera` and `peripheral` public APIs.

use core::f32::consts::FRAC_PI_2;

use glam::Vec2;
use vstrem_core::{camera, peripheral};
use vstrem_domain::{
    AspectRatioPreset, DomainError, FovDegrees, GamepadSnapshot, MouseZone, PeripheralMode,
    PeripheralRigState, StageCameraState, UnitFloat,
};

#[test]
fn camera_orbit_pan_zoom_fov_and_guards_are_exact() -> Result<(), DomainError> {
    let mut cam = StageCameraState::default();
    camera::orbit(&mut cam, f32::NAN, 0.5);
    camera::orbit(&mut cam, FRAC_PI_2, 10.0);
    assert!((cam.pitch_rad - 1.45).abs() < f32::EPSILON);
    camera::orbit(&mut cam, 0.0, -20.0);
    assert!((cam.pitch_rad + 1.45).abs() < f32::EPSILON);
    camera::pan(&mut cam, f32::NAN, 1.0);
    camera::pan(&mut cam, 1.0, f32::NAN);
    camera::pan(&mut cam, 2.0, -0.35);
    assert!((cam.target.z + 2.0).abs() < 1e-4 && (cam.target.y - 1.0).abs() < 1e-4);
    camera::pan(&mut cam, 0.0, -20.0);
    assert!((cam.target.y + 5.0).abs() < 1e-5);
    camera::zoom(&mut cam, 0.4);
    assert!((cam.distance - 2.0).abs() < 1e-5);
    camera::zoom(&mut cam, -10.0);
    assert!((cam.distance - 0.4).abs() < f32::EPSILON);
    camera::zoom(&mut cam, 100.0);
    assert!((cam.distance - 8.0).abs() < f32::EPSILON);
    camera::set_fov(&mut cam, FovDegrees::new(65.0)?);
    assert!((cam.fov.get() - 65.0).abs() < f32::EPSILON);
    camera::set_aspect_ratio(&mut cam, AspectRatioPreset::Vertical9x16);
    assert_eq!(cam.aspect_ratio, AspectRatioPreset::Vertical9x16);
    Ok(())
}

#[test]
fn peripheral_gamepad_channels_activate_independently() {
    let snapshots = [
        GamepadSnapshot {
            right_stick: Vec2::Y,
            ..GamepadSnapshot::default()
        },
        GamepadSnapshot {
            left_trigger: UnitFloat::clamped(0.6),
            ..GamepadSnapshot::default()
        },
        GamepadSnapshot {
            right_trigger: UnitFloat::clamped(0.4),
            ..GamepadSnapshot::default()
        },
        GamepadSnapshot {
            buttons_mask: 1,
            ..GamepadSnapshot::default()
        },
    ];
    for gp in snapshots {
        let mut probe = PeripheralRigState::default();
        peripheral::update_rig(
            &mut probe,
            PeripheralRigState {
                gamepad: gp,
                ..PeripheralRigState::default()
            },
        );
        assert_eq!(probe.mode, PeripheralMode::Gamepad);
    }
}

#[test]
fn peripheral_ik_and_hands_free_timeout_are_exact() {
    let mut rig = PeripheralRigState::default();
    peripheral::update_rig(
        &mut rig,
        PeripheralRigState {
            gamepad: GamepadSnapshot {
                left_stick: Vec2::Y,
                right_stick: Vec2::Y,
                left_trigger: UnitFloat::clamped(0.6),
                right_trigger: UnitFloat::clamped(0.4),
                buttons_mask: 1,
            },
            ..PeripheralRigState::default()
        },
    );
    assert!((rig.ik_targets.left_hand.x + 0.12).abs() < 1e-5);
    assert!((rig.ik_targets.left_hand.y - 0.04).abs() < 1e-5);
    assert!((rig.ik_targets.right_hand.y - 0.04).abs() < 1e-5);
    peripheral::tick(&mut rig, f32::NAN);
    assert_eq!(rig.mode, PeripheralMode::Gamepad);
    peripheral::tick(&mut rig, 3.5);
    assert_eq!(rig.mode, PeripheralMode::HandsFree);
}

#[test]
fn peripheral_keyboard_mouse_respects_idle_boundary() {
    let mut rig = PeripheralRigState::default();
    peripheral::update_rig(&mut rig, PeripheralRigState::default());
    assert_eq!(rig.mode, PeripheralMode::HandsFree);
    peripheral::update_rig(
        &mut rig,
        PeripheralRigState {
            mouse_position: Vec2::new(0.01, 0.0),
            ..PeripheralRigState::default()
        },
    );
    assert_eq!(rig.mode, PeripheralMode::HandsFree);
    peripheral::update_rig(
        &mut rig,
        PeripheralRigState {
            mouse_zone: MouseZone::LeftClick,
            ..PeripheralRigState::default()
        },
    );
    assert_eq!(rig.mode, PeripheralMode::KeyboardMouse);
    assert!((rig.ik_targets.right_finger_curl.get() - 0.75).abs() < f32::EPSILON);
}
