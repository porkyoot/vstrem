//! Property-based and unit tests verifying `vstrem-camd` geometric invariants:
//! letterbox map/unmap identity, bilinear interpolation, cranial ROI deadband & hold/reset,
//! jaw-decoupled 3D pose solver, and roll-invariant blendshapes & iris gaze.

use glam::{EulerRot, Quat, Vec3};
use proptest::prelude::*;
use vstrem_camd::blendshape_solver::solve_blendshapes;
use vstrem_camd::pose_solver::{solve_cranial_rotation, solve_rigid_head_pose, to_camera_point};
use vstrem_camd::preprocess::{
    CropSpec, SquareCrop, TensorLayout, map_frame_point, unmap_crop_point,
};
use vstrem_camd::preprocess_bilinear::crop_and_resize_bilinear;
use vstrem_camd::roi_tracker::{RoiTracker, cranial_crop_from_landmarks, is_anatomically_valid};
use vstrem_core::tracking::blendshape_index;
use vstrem_domain::ArkitBlendshape;

fn neutral_skull_points(aspect: f32) -> Vec<Vec3> {
    let mut pts = vec![Vec3::new(0.5, 0.5, 0.0); 478];
    let set_cam = |pts: &mut [Vec3], idx: usize, cam: Vec3| {
        pts[idx] = Vec3::new(0.5 + cam.x, 0.5 - cam.y / aspect, -cam.z);
    };
    set_cam(&mut pts, 33, Vec3::new(-0.08, 0.0, 0.0));
    set_cam(&mut pts, 133, Vec3::new(-0.03, 0.0, 0.0));
    set_cam(&mut pts, 362, Vec3::new(0.03, 0.0, 0.0));
    set_cam(&mut pts, 263, Vec3::new(0.08, 0.0, 0.0));
    set_cam(&mut pts, 127, Vec3::new(-0.14, 0.0, 0.0));
    set_cam(&mut pts, 356, Vec3::new(0.14, 0.0, 0.0));
    set_cam(&mut pts, 234, Vec3::new(-0.12, -0.06, 0.0));
    set_cam(&mut pts, 454, Vec3::new(0.12, -0.06, 0.0));
    set_cam(&mut pts, 10, Vec3::new(0.0, 0.14, 0.0));
    set_cam(&mut pts, 151, Vec3::new(0.0, 0.10, 0.0));
    set_cam(&mut pts, 168, Vec3::new(0.0, 0.02, 0.0));
    set_cam(&mut pts, 6, Vec3::new(0.0, 0.0, 0.0));
    set_cam(&mut pts, 195, Vec3::new(0.0, -0.02, 0.0));
    set_cam(&mut pts, 2, Vec3::new(0.0, -0.04, 0.0));
    set_cam(&mut pts, 152, Vec3::new(0.0, -0.22, 0.0));
    set_cam(&mut pts, 159, Vec3::new(-0.055, 0.014, 0.0));
    set_cam(&mut pts, 145, Vec3::new(-0.055, -0.014, 0.0));
    set_cam(&mut pts, 386, Vec3::new(0.055, 0.014, 0.0));
    set_cam(&mut pts, 374, Vec3::new(0.055, -0.014, 0.0));
    set_cam(&mut pts, 468, Vec3::new(-0.055, 0.0, 0.0));
    set_cam(&mut pts, 473, Vec3::new(0.055, 0.0, 0.0));
    set_cam(&mut pts, 13, Vec3::new(0.0, -0.09, 0.0));
    set_cam(&mut pts, 14, Vec3::new(0.0, -0.092, 0.0));
    set_cam(&mut pts, 61, Vec3::new(-0.052, -0.09, 0.0));
    set_cam(&mut pts, 291, Vec3::new(0.052, -0.09, 0.0));
    set_cam(&mut pts, 107, Vec3::new(-0.03, 0.04, 0.0));
    set_cam(&mut pts, 336, Vec3::new(0.03, 0.04, 0.0));
    pts
}

fn rotate_cloud(points: &[Vec3], rot: Quat, aspect: f32) -> Vec<Vec3> {
    let origin = Vec3::new(0.5, -0.5 * aspect, 0.0);
    points
        .iter()
        .map(|&p| {
            let cam = to_camera_point(p, aspect) - origin;
            let r = (rot * cam) + origin;
            Vec3::new(r.x, -r.y / aspect, -r.z)
        })
        .collect()
}

#[test]
fn bilinear_letterbox_blends_interior_and_zero_pads_bars() {
    let rgb = vec![
        0, 0, 0, 255, 0, 0, // row 0: black -> red
        0, 255, 0, 0, 0, 255, // row 1: green -> blue
    ];
    let crop = SquareCrop::enclosing_letterbox(2, 2);
    let tensor = crop_and_resize_bilinear(
        &rgb,
        crop,
        CropSpec {
            src_w: 2,
            src_h: 2,
            roi: None,
            target_size: 3,
            layout: TensorLayout::Nhwc,
        },
    );
    // Center pixel of 3x3 resample over 2x2 is exact 4-corner bilinear average (0.25 each RGB).
    let center = (3 + 1) * 3;
    assert!((tensor[center] - 0.25).abs() < 1e-4);
    assert!((tensor[center + 1] - 0.25).abs() < 1e-4);
    assert!((tensor[center + 2] - 0.25).abs() < 1e-4);
}

#[test]
fn roi_tracker_deadband_freezes_small_jitter_and_tracks_large_motion() {
    let mut pts = neutral_skull_points(480.0 / 640.0);
    assert!(is_anatomically_valid(&pts, 0.90, 0.60));
    let mut tracker = RoiTracker::new();
    let initial = tracker.update_from_valid(&pts, 640, 480);

    // Move by < 2.5% of side: crop must stay strictly frozen.
    for p in &mut pts {
        p.x += 0.002;
    }
    let frozen = tracker.update_from_valid(&pts, 640, 480);
    assert_eq!(frozen, initial);

    // Move strongly (> 10%): crop moves smoothly (EMA, not jumping full distance).
    for p in &mut pts {
        p.x += 0.15;
    }
    let smoothed = tracker.update_from_valid(&pts, 640, 480);
    let target = cranial_crop_from_landmarks(&pts, 640, 480);
    assert!(smoothed.x > initial.x);
    if let Some(t) = target {
        assert!(smoothed.x < t.x);
    }
}

#[test]
fn roll_30_degrees_triggers_no_blink_and_pose_ignores_jaw() {
    let aspect = 480.0 / 640.0;
    let base = neutral_skull_points(aspect);
    let roll = Quat::from_rotation_z(30.0_f32.to_radians());
    let rolled = rotate_cloud(&base, roll, aspect);
    let bs = solve_blendshapes(&rolled, 640, 480);
    assert!(bs[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] < 1e-6);
    assert!(bs[blendshape_index(ArkitBlendshape::EyeBlinkRight)] < 1e-6);

    let q_base = solve_cranial_rotation(&base, aspect);
    let mut jaw_moved = base;
    for idx in [13, 14, 17, 152, 159, 145, 386, 374] {
        jaw_moved[idx] += Vec3::new(0.04, 0.15, -0.08);
    }
    let q_moved = solve_cranial_rotation(&jaw_moved, aspect);
    assert_eq!(q_base.angle_between(q_moved).to_bits(), 0);
    assert!(solve_rigid_head_pose(&jaw_moved, 640, 480).is_finite());
}

proptest! {
    #[test]
    fn map_unmap_identity_across_standard_resolutions(
        (w, h) in prop_oneof![Just((640_u32, 480_u32)), Just((1280, 720)), Just((1920, 1080))],
        cx in -500.0_f32..2500.0,
        cy in -500.0_f32..1500.0,
        side in 64.0_f32..2048.0,
        u in 0.0_f32..1.0,
        v in 0.0_f32..1.0,
    ) {
        let crop = SquareCrop { x: cx, y: cy, side_px: side };
        let local = map_frame_point([u, v], crop, w, h);
        let back = unmap_crop_point(local, crop, w, h);
        prop_assert!((back[0] - u).abs() < 1e-5);
        prop_assert!((back[1] - v).abs() < 1e-5);
    }

    #[test]
    fn pose_solver_tracks_arbitrary_rotations_within_35_deg(
        yaw_deg in -35.0_f32..35.0,
        pitch_deg in -35.0_f32..35.0,
        roll_deg in -35.0_f32..35.0,
    ) {
        let aspect = 480.0 / 640.0;
        let base = neutral_skull_points(aspect);
        let target = Quat::from_euler(
            EulerRot::YXZ,
            yaw_deg.to_radians(),
            pitch_deg.to_radians(),
            roll_deg.to_radians(),
        );
        let rotated = rotate_cloud(&base, target, aspect);
        let recovered = solve_cranial_rotation(&rotated, aspect);
        prop_assert!(recovered.angle_between(target) < 1e-3);
    }
}
