//! Pure 3D gizmo drag-delta and gaze-reticle intersection math (`screen-04`, `07`, `12`).

use glam::Vec3;

use super::gizmo::{GizmoAxis, Ray3, ray_plane_intersection};

/// Consecutive pointer rays for one drag step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragRays {
    /// Ray at the previous pointer position.
    pub prev: Ray3,
    /// Ray at the current pointer position.
    pub curr: Ray3,
}

/// Computes the signed rotation delta in radians around `axis` between two consecutive rays.
#[must_use]
pub fn compute_ring_drag_delta(rays: DragRays, center: Vec3, axis: GizmoAxis) -> f32 {
    let normal = axis.unit_vec();
    let Some((_, p0)) = ray_plane_intersection(rays.prev, center, normal) else {
        return 0.0;
    };
    let Some((_, p1)) = ray_plane_intersection(rays.curr, center, normal) else {
        return 0.0;
    };
    let v0 = (p0 - center).normalize_or_zero();
    let v1 = (p1 - center).normalize_or_zero();
    normal.dot(v0.cross(v1)).atan2(v0.dot(v1))
}

/// Computes the signed translation delta in meters along `axis` between two consecutive rays.
#[must_use]
pub fn compute_axis_drag_delta(rays: DragRays, center: Vec3, axis: GizmoAxis) -> f32 {
    let dir = axis.unit_vec();
    let s0 = closest_axis_param(rays.prev, center, dir);
    let s1 = closest_axis_param(rays.curr, center, dir);
    (s1 - s0).clamp(-2.0, 2.0)
}

fn closest_axis_param(ray: Ray3, center: Vec3, dir: Vec3) -> f32 {
    let w = ray.origin - center;
    let dd = ray.dir.dot(dir);
    if dd.abs() > 0.9999 {
        return 0.0;
    }
    let denom = dd.mul_add(-dd, 1.0);
    dd.mul_add(-ray.dir.dot(w), dir.dot(w)) / denom
}

/// Computes the clamped 3D gaze convergence reticle position on plane `z = plane_z` (`screen-07`).
#[must_use]
pub fn compute_gaze_reticle_position(ray: Ray3, plane_z: f32) -> Option<Vec3> {
    let (_, hit) = ray_plane_intersection(ray, Vec3::new(0.0, 0.0, plane_z), Vec3::Z)?;
    Some(Vec3::new(
        hit.x.clamp(-0.8, 0.8),
        hit.y.clamp(0.9, 2.0),
        plane_z,
    ))
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{
        DragRays, GizmoAxis, Ray3, compute_axis_drag_delta, compute_gaze_reticle_position,
        compute_ring_drag_delta,
    };

    #[test]
    fn computes_finite_ring_axis_and_reticle_deltas() {
        let r0 = Ray3 {
            origin: Vec3::new(0.2, 1.4, 2.0),
            dir: Vec3::NEG_Z,
        };
        let r1 = Ray3 {
            origin: Vec3::new(0.4, 1.4, 2.0),
            dir: Vec3::NEG_Z,
        };
        assert!(
            (compute_axis_drag_delta(DragRays { prev: r0, curr: r1 }, Vec3::Y * 1.4, GizmoAxis::X)
                - 0.2)
                .abs()
                < 1e-4
        );
        assert!(
            compute_ring_drag_delta(DragRays { prev: r0, curr: r0 }, Vec3::Y * 1.4, GizmoAxis::Z)
                .abs()
                < 1e-6
        );
        assert_eq!(
            compute_gaze_reticle_position(r0, 0.85),
            Some(Vec3::new(0.2, 1.4, 0.85))
        );
    }
}
