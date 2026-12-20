//! Unit & `proptest` algebraic verification for pure 3D gizmo ray-casting (`vstrem-core::gizmo`).

use glam::{Mat4, Vec2, Vec3, Vec4};
use proptest::prelude::*;
use vstrem_core::gizmo::{
    GizmoAxis, GizmoHandle, MoveScaleSpec, Ray3, RingSpec, ScreenViewport, pick_move_scale_gizmo,
    pick_rotation_ring, project_world_to_screen, ray_plane_intersection, ray_ring_distance,
    ray_segment_distance, ray_sphere_distance,
};
use vstrem_core::gizmo_drag::{
    DragRays, compute_axis_drag_delta, compute_gaze_reticle_position, compute_ring_drag_delta,
};

fn test_view_proj() -> Mat4 {
    let eye = Vec3::new(0.0, 1.4, 2.5);
    let center = Vec3::new(0.0, 1.4, 0.0);
    let f = (center - eye).normalize_or_zero();
    let s = f.cross(Vec3::Y).normalize_or_zero();
    let u = s.cross(f);
    let view = Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    );
    let fl = 1.0 / (45.0_f32.to_radians() * 0.5).tan();
    let r = 50.0 / (0.05 - 50.0);
    let proj = Mat4::from_cols(
        Vec4::new(fl / (16.0 / 9.0), 0.0, 0.0, 0.0),
        Vec4::new(0.0, fl, 0.0, 0.0),
        Vec4::new(0.0, 0.0, r, -1.0),
        Vec4::new(0.0, 0.0, r * 0.05, 0.0),
    );
    proj * view
}

const fn test_vp() -> ScreenViewport {
    ScreenViewport {
        min: Vec2::new(100.0, 50.0),
        size: Vec2::new(1280.0, 720.0),
    }
}

const fn ray_z(x: f32, y: f32) -> Ray3 {
    Ray3 {
        origin: Vec3::new(x, y, 2.0),
        dir: Vec3::NEG_Z,
    }
}

#[test]
fn screen_projection_and_unprojection_roundtrip_and_guard_invalid_inputs() {
    let vp_mat = test_view_proj();
    let inv_vp = vp_mat.inverse();
    let vp = test_vp();
    let target = Vec3::new(0.25, 1.55, 0.1);
    let screen = project_world_to_screen(target, vp_mat, vp);
    assert!(screen.is_some_and(|pos| {
        Ray3::from_screen(pos, vp, inv_vp).is_some_and(|r| {
            r.dir.dot((target - r.origin).normalize()) > 0.999
                && (r.origin - Vec3::new(0.0, 1.4, 2.45)).length() < 0.05
        })
    }));
    assert!(project_world_to_screen(Vec3::new(0.0, 1.4, 3.0), vp_mat, vp).is_none());
    assert!(project_world_to_screen(Vec3::NAN, vp_mat, vp).is_none());
    let zero_vp = ScreenViewport {
        min: Vec2::ZERO,
        size: Vec2::ZERO,
    };
    assert!(project_world_to_screen(target, vp_mat, zero_vp).is_none());
    assert!(Ray3::from_screen(Vec2::new(200.0, 200.0), zero_vp, inv_vp).is_none());
    assert!(Ray3::from_screen(Vec2::NAN, vp, inv_vp).is_none());
    assert!(Ray3::from_screen(Vec2::new(200.0, 200.0), vp, Mat4::ZERO).is_none());
}

#[test]
fn ray_sphere_and_plane_intersections_handle_hits_misses_inside_and_behind() {
    let ray = Ray3 {
        origin: Vec3::new(0.0, 0.0, 3.0),
        dir: Vec3::NEG_Z,
    };
    assert!(ray_sphere_distance(ray, Vec3::ZERO, 0.0).is_none());
    assert!(ray_sphere_distance(ray, Vec3::new(5.0, 0.0, 0.0), 0.5).is_none());
    assert!(ray_sphere_distance(ray, Vec3::ZERO, 1.0).is_some_and(|t| (t - 2.0).abs() < 1e-4));
    let inside = Ray3 {
        origin: Vec3::ZERO,
        dir: Vec3::NEG_Z,
    };
    assert!(ray_sphere_distance(inside, Vec3::ZERO, 1.0).is_some_and(|t| (t - 1.0).abs() < 1e-4));
    let behind = Ray3 {
        origin: Vec3::new(0.0, 0.0, -3.0),
        dir: Vec3::NEG_Z,
    };
    assert!(ray_sphere_distance(behind, Vec3::ZERO, 1.0).is_none());
    let plane = ray_plane_intersection(ray, Vec3::ZERO, Vec3::Z);
    assert!(plane.is_some_and(|(t, p)| (t - 3.0).abs() < 1e-4 && p.length() < 1e-4));
    assert!(ray_plane_intersection(ray, Vec3::ZERO, Vec3::X).is_none());
    assert!(ray_plane_intersection(behind, Vec3::ZERO, Vec3::Z).is_none());
}

#[test]
fn picks_rotation_rings_on_hit_and_miss() {
    let center = Vec3::new(0.0, 1.4, 0.0);
    let r_z = ray_z(0.25, 1.4);
    assert_eq!(
        pick_rotation_ring(r_z, center, 0.25, 0.04),
        Some(GizmoAxis::Z)
    );
    assert_eq!(
        pick_rotation_ring(ray_z(0.8, 1.4), center, 0.25, 0.04),
        None
    );
    let spec = RingSpec {
        center,
        axis: GizmoAxis::Z,
        radius: 0.25,
        tolerance: 0.04,
    };
    assert!(ray_ring_distance(r_z, spec).is_some());
}

#[test]
fn computes_exact_signed_rotation_delta_and_guards_degenerate_rays() {
    let center = Vec3::new(0.0, 1.4, 0.0);
    let r_z = ray_z(0.25, 1.4);
    let r_curr = ray_z(0.0, 1.65);
    let delta = compute_ring_drag_delta(
        DragRays {
            prev: r_z,
            curr: r_curr,
        },
        center,
        GizmoAxis::Z,
    );
    assert!((delta - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
    let parallel = Ray3 {
        origin: Vec3::new(0.0, 1.4, 2.0),
        dir: Vec3::X,
    };
    let d_par = compute_ring_drag_delta(
        DragRays {
            prev: parallel,
            curr: r_curr,
        },
        center,
        GizmoAxis::Z,
    );
    assert!(d_par.abs() < 1e-6);
    let d_zero = compute_ring_drag_delta(
        DragRays {
            prev: ray_z(0.0, 1.4),
            curr: r_curr,
        },
        center,
        GizmoAxis::Z,
    );
    assert!(d_zero.abs() < 1e-6);
}

#[test]
fn picks_move_scale_gizmo_handles_cleanly() {
    let center = Vec3::new(0.0, 1.2, 0.0);
    let spec = MoveScaleSpec {
        center,
        axis_len: 0.35,
        hit_radius: 0.04,
    };
    assert_eq!(
        pick_move_scale_gizmo(ray_z(0.0, 1.2), spec),
        Some(GizmoHandle::UniformScale)
    );
    assert_eq!(
        pick_move_scale_gizmo(ray_z(0.25, 1.2), spec),
        Some(GizmoHandle::TranslateAxis(GizmoAxis::X))
    );
    assert_eq!(
        pick_move_scale_gizmo(ray_z(0.0, 1.45), spec),
        Some(GizmoHandle::TranslateAxis(GizmoAxis::Y))
    );
    let (t_seg, d_seg) = ray_segment_distance(ray_z(0.25, 1.2), center, center + Vec3::X * 0.35);
    assert!((t_seg - 2.0).abs() < 1e-4 && d_seg < 1e-4);
}

#[test]
fn computes_axis_drag_and_clamped_gaze_reticle() {
    let center = Vec3::new(0.0, 1.2, 0.0);
    let rays = DragRays {
        prev: ray_z(0.25, 1.2),
        curr: ray_z(0.45, 1.2),
    };
    assert!((compute_axis_drag_delta(rays, center, GizmoAxis::X) - 0.20).abs() < 1e-4);
    let parallel = Ray3 {
        origin: Vec3::new(0.0, 1.2, 2.0),
        dir: Vec3::X,
    };
    let d_par = compute_axis_drag_delta(
        DragRays {
            prev: parallel,
            curr: parallel,
        },
        center,
        GizmoAxis::X,
    );
    assert!(d_par.abs() < 1e-6);
    assert_eq!(
        compute_gaze_reticle_position(ray_z(1.5, 2.5), 0.85),
        Some(Vec3::new(0.8, 2.0, 0.85))
    );
}

proptest! {
    #[test]
    fn axis_drag_is_always_finite_and_antisymmetric(
        x0 in -0.5_f32..0.5,
        x1 in -0.5_f32..0.5,
        y0 in 1.0_f32..1.8,
        y1 in 1.0_f32..1.8,
    ) {
        let center = Vec3::new(0.0, 1.4, 0.0);
        let fwd = compute_axis_drag_delta(DragRays { prev: ray_z(x0, y0), curr: ray_z(x1, y1) }, center, GizmoAxis::X);
        let rev = compute_axis_drag_delta(DragRays { prev: ray_z(x1, y1), curr: ray_z(x0, y0) }, center, GizmoAxis::X);
        prop_assert!(fwd.is_finite());
        prop_assert!((fwd + rev).abs() < 1e-4);
        prop_assert!((-2.0..=2.0).contains(&fwd));
    }
}
