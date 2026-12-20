//! Boundary and non-orthogonal geometric tests for `vstrem-core::gizmo` and `gizmo_drag`.

use glam::{Mat4, Vec2, Vec3, Vec4};
use vstrem_core::gizmo::{
    GizmoAxis, GizmoHandle, MoveScaleSpec, Ray3, ScreenViewport, pick_move_scale_gizmo,
    project_world_to_screen, ray_plane_intersection, ray_segment_distance, ray_sphere_distance,
};
use vstrem_core::gizmo_drag::{DragRays, compute_axis_drag_delta};

const fn vp_ok() -> ScreenViewport {
    ScreenViewport {
        min: Vec2::new(100.0, 50.0),
        size: Vec2::new(1280.0, 720.0),
    }
}

#[test]
fn from_screen_and_projection_guard_every_degenerate_input() {
    let vp = vp_ok();
    let pos = Vec2::new(740.0, 410.0);
    let nan_mat = Mat4::from_cols_array(&[f32::NAN; 16]);
    let negative_width_vp = ScreenViewport {
        min: Vec2::ZERO,
        size: Vec2::new(-10.0, 720.0),
    };
    let negative_height_vp = ScreenViewport {
        min: Vec2::ZERO,
        size: Vec2::new(1280.0, -10.0),
    };
    assert!(Ray3::from_screen(pos, vp, nan_mat).is_none());
    assert!(Ray3::from_screen(pos, negative_width_vp, Mat4::IDENTITY).is_none());
    assert!(Ray3::from_screen(pos, negative_height_vp, Mat4::IDENTITY).is_none());
    assert!(project_world_to_screen(Vec3::ZERO, nan_mat, vp).is_none());
    assert!(project_world_to_screen(Vec3::ZERO, Mat4::IDENTITY, negative_width_vp).is_none());
    assert!(project_world_to_screen(Vec3::ZERO, Mat4::IDENTITY, negative_height_vp).is_none());
    let zero_dir = Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::ZERO, Vec4::W);
    assert!(Ray3::from_screen(pos, vp, zero_dir).is_none());
}

#[test]
fn from_screen_enforces_exact_homogeneous_w_thresholds() {
    let vp = vp_ok();
    let center = Vec2::new(740.0, 410.0);
    let near_small = Mat4::from_cols(
        Vec4::X,
        Vec4::Y,
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::new(0.0, 0.0, 0.0, 5e-6),
    );
    let both_exact = Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::Z, Vec4::new(0.0, 0.0, 0.0, 1e-5));
    let far_small = Mat4::from_cols(
        Vec4::X,
        Vec4::Y,
        Vec4::new(0.0, 0.0, 1.0, 5e-6 - 1.0),
        Vec4::W,
    );
    assert!(Ray3::from_screen(center, vp, near_small).is_none());
    assert!(Ray3::from_screen(center, vp, far_small).is_none());
    assert!(Ray3::from_screen(center, vp, both_exact).is_some());
}

#[test]
fn sphere_tangent_plane_diagonal_and_segment_oblique_intersections_are_exact() {
    let tangent = Ray3 {
        origin: Vec3::new(1.0, 0.0, 3.0),
        dir: Vec3::NEG_Z,
    };
    assert!(ray_sphere_distance(tangent, Vec3::ZERO, 1.0).is_some_and(|t| (t - 3.0).abs() < 1e-4));

    let diag = Ray3 {
        origin: Vec3::new(0.0, 0.0, 4.0),
        dir: Vec3::new(0.0, 0.6, -0.8),
    };
    assert!(
        ray_plane_intersection(diag, Vec3::ZERO, Vec3::Z)
            .is_some_and(|(t, _)| (t - 5.0).abs() < 1e-4)
    );
    let near_par = Ray3 {
        origin: Vec3::new(0.0, 0.0, 1.0),
        dir: Vec3::new(0.0, 0.0, -5e-6),
    };
    let exact_par = Ray3 {
        origin: Vec3::new(0.0, 0.0, 1.0),
        dir: Vec3::new(0.0, 0.0, -1e-5),
    };
    assert!(ray_plane_intersection(near_par, Vec3::ZERO, Vec3::Z).is_none());
    assert!(ray_plane_intersection(exact_par, Vec3::ZERO, Vec3::Z).is_some());

    let oblique = Ray3 {
        origin: Vec3::new(0.0, 0.0, 1.0),
        dir: Vec3::new(0.6, 0.0, -0.8),
    };
    let (t_seg, d_seg) = ray_segment_distance(oblique, Vec3::ZERO, Vec3::X);
    assert!((t_seg - 1.25).abs() < 1e-4 && d_seg < 1e-4);
}

#[test]
fn move_scale_radii_and_perspective_axis_drag_are_exact() {
    let center = Vec3::new(0.5, 1.2, 0.0);
    let spec = MoveScaleSpec {
        center,
        axis_len: 0.35,
        hit_radius: 0.04,
    };
    let scale_rim = Ray3 {
        origin: Vec3::new(0.5, 1.2 - 0.048, 2.0),
        dir: Vec3::NEG_Z,
    };
    assert_eq!(
        pick_move_scale_gizmo(scale_rim, spec),
        Some(GizmoHandle::UniformScale)
    );
    let past_tip = Ray3 {
        origin: Vec3::new(0.5 + 0.50, 1.2, 2.0),
        dir: Vec3::NEG_Z,
    };
    assert_eq!(pick_move_scale_gizmo(past_tip, spec), None);

    let center_z = Vec3::new(0.5, 1.2, 0.5);
    let eye = Vec3::new(0.0, 1.2, 2.5);
    let prev = Ray3 {
        origin: eye,
        dir: (center_z - eye).normalize(),
    };
    let curr = Ray3 {
        origin: eye,
        dir: (center_z + Vec3::X * 0.5 - eye).normalize(),
    };
    let delta = compute_axis_drag_delta(DragRays { prev, curr }, center_z, GizmoAxis::X);
    assert!((delta - 0.5).abs() < 1e-4);

    let exact_edge = Ray3 {
        origin: Vec3::new(0.0, 1.2, 2.5),
        dir: Vec3::new(0.9999, 0.0, 0.0),
    };
    let d_edge = compute_axis_drag_delta(
        DragRays {
            prev: exact_edge,
            curr: prev,
        },
        center_z,
        GizmoAxis::X,
    );
    assert!((d_edge - 0.5).abs() < 1e-3);
}
