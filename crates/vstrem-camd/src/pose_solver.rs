//! Rigid multi-point 3D cranial head pose solver decoupled from jaw and eyelid landmarks.

use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

use crate::preprocess::u32_to_f32;

const REF_EYE_SPAN: f32 = 0.16;
const TRANSLATION_XY_GAIN: f32 = 0.4;
const TRANSLATION_Z_GAIN: f32 = 0.25;

/// Converts a full-frame normalized landmark into right-handed camera coordinates (`+X` right, `+Y` up, `+Z` toward camera).
#[must_use]
pub fn to_camera_point(pt: Vec3, aspect_h_over_w: f32) -> Vec3 {
    Vec3::new(pt.x, -pt.y * aspect_h_over_w, -pt.z)
}

/// Solves a rigid 6DoF head transform from upper/mid-skull landmarks only (zero jaw/lip/eyelid points).
#[must_use]
pub fn solve_rigid_head_pose(points: &[Vec3], frame_w: u32, frame_h: u32) -> Mat4 {
    if points.len() < 455 {
        return Mat4::IDENTITY;
    }
    let fw = u32_to_f32(frame_w).max(1.0);
    let fh = u32_to_f32(frame_h).max(1.0);
    let aspect = fh / fw;

    let rotation = solve_cranial_rotation(points, aspect);
    let translation = solve_rigid_translation(points, aspect);
    Mat4::from_rotation_translation(rotation, translation)
}

/// Computes the orthonormal cranial quaternion via Gram-Schmidt on rigid eye, temple, forehead, and nasal vectors.
#[must_use]
pub fn solve_cranial_rotation(points: &[Vec3], aspect_h_over_w: f32) -> Quat {
    let q = |idx: usize| to_camera_point(points[idx], aspect_h_over_w);

    let outer_canthi = q(263) - q(33);
    let inner_canthi = q(362) - q(133);
    let temples = q(356) - q(127);
    let v_right = outer_canthi * 0.45 + inner_canthi * 0.25 + temples * 0.30;

    let forehead = q(10).midpoint(q(151));
    let nasal_bridge = (q(168) + q(6) + q(195) + q(2)) * 0.25;
    let v_up = forehead - nasal_bridge;

    let x_axis = v_right.normalize_or_zero();
    let z_axis = x_axis.cross(v_up).normalize_or_zero();
    let y_axis = z_axis.cross(x_axis).normalize_or_zero();

    if x_axis.length_squared() < 1e-6
        || y_axis.length_squared() < 1e-6
        || z_axis.length_squared() < 1e-6
    {
        return Quat::IDENTITY;
    }
    Quat::from_mat3(&Mat3::from_cols(x_axis, y_axis, z_axis)).normalize()
}

fn solve_rigid_translation(points: &[Vec3], aspect_h_over_w: f32) -> Vec3 {
    let eye_mid = points[33].midpoint(points[263]);
    let nasal_mid = points[168].midpoint(points[2]);
    let center = eye_mid.midpoint(nasal_mid);

    let left = Vec2::new(points[33].x, points[33].y * aspect_h_over_w);
    let right = Vec2::new(points[263].x, points[263].y * aspect_h_over_w);
    let eye_span = (right - left).length().max(1e-4);

    let tx = (center.x - 0.5) * TRANSLATION_XY_GAIN;
    let ty = (0.5 - center.y) * TRANSLATION_XY_GAIN;
    let tz = ((eye_span - REF_EYE_SPAN) / REF_EYE_SPAN).clamp(-2.0, 2.0) * TRANSLATION_Z_GAIN;
    Vec3::new(tx, ty, tz)
}

#[cfg(test)]
mod tests {
    use glam::{EulerRot, Quat, Vec3};
    use proptest::prelude::*;

    use super::{solve_cranial_rotation, solve_rigid_head_pose, to_camera_point};

    fn neutral_skull_points(aspect: f32) -> Vec<Vec3> {
        let mut pts = vec![Vec3::new(0.5, 0.5, 0.0); 468];
        let set_cam = |pts: &mut [Vec3], idx: usize, cam: Vec3| {
            let p = Vec3::new(0.5 + cam.x, 0.5 - cam.y / aspect, -cam.z);
            pts[idx] = p;
        };
        set_cam(&mut pts, 33, Vec3::new(-0.08, 0.0, 0.0));
        set_cam(&mut pts, 133, Vec3::new(-0.03, 0.0, 0.0));
        set_cam(&mut pts, 362, Vec3::new(0.03, 0.0, 0.0));
        set_cam(&mut pts, 263, Vec3::new(0.08, 0.0, 0.0));
        set_cam(&mut pts, 127, Vec3::new(-0.14, 0.0, 0.0));
        set_cam(&mut pts, 356, Vec3::new(0.14, 0.0, 0.0));
        set_cam(&mut pts, 10, Vec3::new(0.0, 0.14, 0.0));
        set_cam(&mut pts, 151, Vec3::new(0.0, 0.10, 0.0));
        set_cam(&mut pts, 168, Vec3::new(0.0, 0.02, 0.0));
        set_cam(&mut pts, 6, Vec3::new(0.0, 0.0, 0.0));
        set_cam(&mut pts, 195, Vec3::new(0.0, -0.02, 0.0));
        set_cam(&mut pts, 2, Vec3::new(0.0, -0.04, 0.0));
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
    fn jaw_and_eyelid_motion_produce_zero_rotation_change() {
        let aspect = 480.0 / 640.0;
        let base = neutral_skull_points(aspect);
        let q_base = solve_cranial_rotation(&base, aspect);
        assert!(q_base.angle_between(Quat::IDENTITY) < 1e-3);

        let mut moved = base;
        for idx in [13, 14, 17, 152, 159, 145, 386, 374] {
            moved[idx] += Vec3::new(0.05, 0.18, -0.09);
        }
        let q_moved = solve_cranial_rotation(&moved, aspect);
        assert_eq!(q_base.angle_between(q_moved).to_bits(), 0);
        assert!(solve_rigid_head_pose(&moved, 640, 480).is_finite());
    }

    proptest! {
        #[test]
        fn recovers_synthetic_yaw_pitch_roll_accurately(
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
            prop_assert!(
                recovered.angle_between(target) < 2e-3,
                "angle error {} rad for ({yaw_deg}, {pitch_deg}, {roll_deg})",
                recovered.angle_between(target)
            );
        }
    }
}
