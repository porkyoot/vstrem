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
