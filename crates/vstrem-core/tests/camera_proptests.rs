//! Property-based tests for `vstrem_core::camera::tick` shortest angular path.

use std::f32::consts::PI;

use proptest::prelude::*;
use vstrem_core::camera;
use vstrem_domain::{CameraPreset, CameraPresetSlot, FovDegrees, StageCameraState};

fn wrapped_delta(from: f32, to: f32) -> f32 {
    (to - from).sin().atan2((to - from).cos())
}

#[test]
fn reduced_motion_snaps_directly_to_preset() {
    let mut cam = StageCameraState::default();
    let goal = CameraPreset {
        yaw_rad: 1.25,
        pitch_rad: -0.2,
        distance: 3.5,
        target: glam::Vec3::new(0.1, 1.1, 0.0),
        fov: FovDegrees::default(),
    };
    cam.presets[CameraPresetSlot::Slot2.index()] = Some(goal);
    camera::select_preset(&mut cam, CameraPresetSlot::Slot2, true);
    assert!((cam.yaw_rad - 1.25).abs() < 1e-6);
    assert!(cam.transition_target.is_none());
}

#[test]
fn yaw_transition_takes_shortest_path_across_pi_boundary() {
    let mut cam = StageCameraState::default();
    camera::orbit(&mut cam, -3.10, 0.0);
    camera::save_preset(&mut cam, CameraPresetSlot::Slot1);
    let mut cam2 = StageCameraState::default();
    camera::orbit(&mut cam2, 3.10, 0.0);
    cam2.presets = cam.presets;
    camera::select_preset(&mut cam2, CameraPresetSlot::Slot1, false);
    for _ in 0..30 {
        camera::tick(&mut cam2, 16.0, false);
        assert!(cam2.yaw_rad.abs() > 2.9);
    }
}

#[test]
fn toggle_projection_and_reset_transitions_settle_cleanly() {
    let mut cam = StageCameraState::default();
    camera::toggle_projection(&mut cam);
    assert_eq!(
        cam.projection,
        vstrem_domain::CameraProjection::Orthographic
    );
    camera::orbit(&mut cam, 0.8, 0.2);
    camera::reset(&mut cam, false);
    assert!(cam.transition_target.is_some());
    for _ in 0..120 {
        camera::tick(&mut cam, 16.0, false);
    }
    assert!(cam.transition_target.is_none() && cam.yaw_rad.abs() < 1e-3);
    camera::orbit(&mut cam, 1.0, 0.2);
    camera::reset(&mut cam, true);
    assert!(cam.transition_target.is_none() && cam.yaw_rad.abs() < 1e-5);
}

proptest! {
    #[test]
    fn camera_tick_takes_shortest_angular_path_to_preset(
        start_yaw in -PI..=PI,
        goal_yaw in -PI..=PI,
        dt_ms in 4.0_f32..32.0_f32,
    ) {
        let mut cam = StageCameraState {
            yaw_rad: start_yaw,
            ..StageCameraState::default()
        };
        let goal = CameraPreset {
            yaw_rad: goal_yaw,
            pitch_rad: 0.0,
            distance: 2.0,
            target: glam::Vec3::ZERO,
            fov: FovDegrees::default(),
        };
        cam.presets[CameraPresetSlot::Slot1.index()] = Some(goal);
        camera::select_preset(&mut cam, CameraPresetSlot::Slot1, false);

        let short_arc = wrapped_delta(start_yaw, goal_yaw);
        camera::tick(&mut cam, dt_ms, false);

        let step = wrapped_delta(start_yaw, cam.yaw_rad);
        prop_assert!(cam.yaw_rad.is_finite());
        prop_assert!(step.abs() <= short_arc.abs() + 1e-4);
        if short_arc.abs() > 1e-3 && short_arc.abs() < PI - 1e-2 {
            prop_assert!(
                step * short_arc >= -1e-6,
                "step={step} moved opposite to short_arc={short_arc}"
            );
        }
    }
}
