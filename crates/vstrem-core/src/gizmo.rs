//! Pure 3D gizmo ray-casting, screen projection, and drag-delta math (`screen-04`, `07`, `12`).

use glam::{Mat4, Vec2, Vec3, Vec4};

/// World-space 3D ray with unit direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray3 {
    /// Ray origin in world meters.
    pub origin: Vec3,
    /// Unit-length ray direction.
    pub dir: Vec3,
}

/// 2D screen viewport rectangle used for projection and unprojection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenViewport {
    /// Top-left corner in logical pixels.
    pub min: Vec2,
    /// Width and height in logical pixels.
    pub size: Vec2,
}

/// Canonical 3D gizmo axis (`X` red, `Y` green, `Z` blue).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GizmoAxis {
    /// World/local `+X` axis (`gizmo_x`).
    X,
    /// World/local `+Y` axis (`gizmo_y`).
    Y,
    /// World/local `+Z` axis (`gizmo_z`).
    Z,
}

impl GizmoAxis {
    /// All three canonical axes in deterministic `X, Y, Z` order.
    pub const ALL: [Self; 3] = [Self::X, Self::Y, Self::Z];

    /// Returns the unit basis vector for this axis.
    #[must_use]
    pub const fn unit_vec(self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }
}

/// Interactive 3D gizmo handle hit by a pointer ray.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GizmoHandle {
    /// Spherical rotation ring around one axis (`screen-04`).
    RotateRing(GizmoAxis),
    /// Translation arrow along one axis (`screen-12`).
    TranslateAxis(GizmoAxis),
    /// Central uniform scale sphere (`screen-12`).
    UniformScale,
    /// 3D ocular convergence reticle (`screen-07`).
    GazeReticle,
}

/// Geometry parameters for a single 3D rotation ring hit test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingSpec {
    /// Ring center in world space.
    pub center: Vec3,
    /// Normal axis of the ring plane.
    pub axis: GizmoAxis,
    /// Ring radius in meters.
    pub radius: f32,
    /// Radial picking tolerance in meters.
    pub tolerance: f32,
}

/// Geometry parameters for a combined Move + Scale 3D gizmo (`screen-12`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveScaleSpec {
    /// Gizmo origin in world space.
    pub center: Vec3,
    /// Length of each XYZ translation arrow in meters.
    pub axis_len: f32,
    /// Picking tube radius around arrows and base radius for the scale sphere.
    pub hit_radius: f32,
}

impl Ray3 {
    /// Unprojects a screen-space pixel coordinate into a world-space [`Ray3`].
    #[must_use]
    pub fn from_screen(pos: Vec2, vp: ScreenViewport, inv_view_proj: Mat4) -> Option<Self> {
        if vp.size.x <= 0.0 || vp.size.y <= 0.0 {
            return None;
        }
        let nx = ((pos.x - vp.min.x) / vp.size.x).mul_add(2.0, -1.0);
        let ny = ((pos.y - vp.min.y) / vp.size.y).mul_add(-2.0, 1.0);
        let near_h = inv_view_proj * Vec4::new(nx, ny, 0.0, 1.0);
        let far_h = inv_view_proj * Vec4::new(nx, ny, 1.0, 1.0);
        if near_h.w.abs() < 1e-5 || far_h.w.abs() < 1e-5 {
            return None;
        }
        let origin = near_h.truncate() / near_h.w;
        let far = far_h.truncate() / far_h.w;
        let dir = (far - origin).normalize_or_zero();
        (dir != Vec3::ZERO).then_some(Self { origin, dir })
    }
}

/// Projects a 3D world-space position into 2D screen coordinates inside `vp`.
#[must_use]
pub fn project_world_to_screen(world: Vec3, view_proj: Mat4, vp: ScreenViewport) -> Option<Vec2> {
    if !world.is_finite() || !view_proj.is_finite() || vp.size.x <= 0.0 || vp.size.y <= 0.0 {
        return None;
    }
    let clip = view_proj * world.extend(1.0);
    if clip.w <= 1e-4 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    let sx = (ndc.x.mul_add(0.5, 0.5)).mul_add(vp.size.x, vp.min.x);
    let sy = (ndc.y.mul_add(-0.5, 0.5)).mul_add(vp.size.y, vp.min.y);
    Some(Vec2::new(sx, sy))
}

/// Computes the nearest non-negative ray parameter `t` intersecting a sphere, if any.
#[must_use]
pub fn ray_sphere_distance(ray: Ray3, center: Vec3, radius: f32) -> Option<f32> {
    if radius <= 0.0 {
        return None;
    }
    let oc = ray.origin - center;
    let b = oc.dot(ray.dir);
    let c = radius.mul_add(-radius, oc.length_squared());
    let disc = b.mul_add(b, -c);
    if disc < 0.0 {
        return None;
    }
    let sqrt_d = disc.sqrt();
    let t_near = -b - sqrt_d;
    if t_near >= 0.0 {
        Some(t_near)
    } else {
        let t_far = -b + sqrt_d;
        (t_far >= 0.0).then_some(t_far)
    }
}

/// Intersects `ray` with plane `(origin, normal)`, returning `(t, world_point)` for `t >= 0`.
#[must_use]
pub fn ray_plane_intersection(ray: Ray3, origin: Vec3, normal: Vec3) -> Option<(f32, Vec3)> {
    let denom = ray.dir.dot(normal);
    if denom.abs() < 1e-5 {
        return None;
    }
    let t = (origin - ray.origin).dot(normal) / denom;
    (t >= 0.0).then(|| (t, ray.origin + ray.dir * t))
}

/// Returns the ray distance `t` if `ray` hits the 3D ring described by `ring`.
#[must_use]
pub fn ray_ring_distance(ray: Ray3, ring: RingSpec) -> Option<f32> {
    let (t, hit) = ray_plane_intersection(ray, ring.center, ring.axis.unit_vec())?;
    let radial_err = ((hit - ring.center).length() - ring.radius).abs();
    (radial_err <= ring.tolerance).then_some(t)
}

/// Returns `(ray_t, distance)` for the closest approach between `ray` (`t >= 0`) and segment `[seg_a, seg_b]`.
#[must_use]
pub fn ray_segment_distance(ray: Ray3, seg_a: Vec3, seg_b: Vec3) -> (f32, f32) {
    let seg_vec = seg_b - seg_a;
    let offset = ray.origin - seg_a;
    let dv = ray.dir.dot(seg_vec);
    let vv = seg_vec.length_squared().max(1e-8);
    let dw = ray.dir.dot(offset);
    let vw = seg_vec.dot(offset);
    let denom = dv.mul_add(-dv, vv).max(1e-8);
    let seg_u = (dv.mul_add(-dw, vw) / denom).clamp(0.0, 1.0);
    let ray_t = seg_u.mul_add(dv, -dw).max(0.0);
    let p_ray = ray.origin + ray.dir * ray_t;
    let p_seg = seg_a + seg_vec * seg_u;
    (ray_t, (p_ray - p_seg).length())
}

/// Picks the closest XYZ spherical rotation ring hit by `ray` (`screen-04`).
#[must_use]
pub fn pick_rotation_ring(
    ray: Ray3,
    center: Vec3,
    radius: f32,
    tolerance: f32,
) -> Option<GizmoAxis> {
    GizmoAxis::ALL
        .into_iter()
        .filter_map(|axis| {
            let spec = RingSpec {
                center,
                axis,
                radius,
                tolerance,
            };
            ray_ring_distance(ray, spec).map(|t| (axis, t))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(axis, _)| axis)
}

/// Picks the central scale sphere or closest XYZ translation arrow (`screen-12`).
#[must_use]
pub fn pick_move_scale_gizmo(ray: Ray3, spec: MoveScaleSpec) -> Option<GizmoHandle> {
    if ray_sphere_distance(ray, spec.center, spec.hit_radius * 1.4).is_some() {
        return Some(GizmoHandle::UniformScale);
    }
    GizmoAxis::ALL
        .into_iter()
        .filter_map(|axis| {
            let tip = spec.center + axis.unit_vec() * spec.axis_len;
            let (t, dist) = ray_segment_distance(ray, spec.center, tip);
            (dist <= spec.hit_radius).then_some((axis, t))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(axis, _)| GizmoHandle::TranslateAxis(axis))
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{GizmoAxis, Ray3, pick_rotation_ring};

    #[test]
    fn picks_z_rotation_ring_on_direct_hit() {
        let ray = Ray3 {
            origin: Vec3::new(0.25, 1.4, 2.0),
            dir: Vec3::NEG_Z,
        };
        assert_eq!(
            pick_rotation_ring(ray, Vec3::new(0.0, 1.4, 0.0), 0.25, 0.04),
            Some(GizmoAxis::Z)
        );
    }
}
