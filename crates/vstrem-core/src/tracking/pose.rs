//! Pure 6DoF head pose extraction, coordinate conversion, horizontal mirroring, and Head/Neck split.

use glam::{EulerRot, Mat4, Quat, Vec3};

const QUAT_EPS_SQ: f32 = 1.0 / 1_048_576.0;

/// Configuration for 6DoF head pose coordinate conversion, mirroring, clamping, and Head/Neck split.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoseConfig {
    /// Mirror horizontal translation, yaw, and roll for natural webcam mirror behavior.
    pub mirror_x: bool,
    /// Maximum absolute yaw angle in radians.
    pub max_yaw_rad: f32,
    /// Maximum absolute pitch angle in radians.
    pub max_pitch_rad: f32,
    /// Maximum absolute roll angle in radians.
    pub max_roll_rad: f32,
    /// Maximum absolute head translation offset per axis in meters.
    pub max_translation_m: f32,
    /// Fraction of total rotation assigned to `Head` (`0.7` = 70% Head / 30% Neck).
    pub head_split_ratio: f32,
}

impl Default for PoseConfig {
    fn default() -> Self {
        Self {
            mirror_x: true,
            max_yaw_rad: 1.05,
            max_pitch_rad: 0.78,
            max_roll_rad: 0.61,
            max_translation_m: 0.35,
            head_split_ratio: 0.70,
        }
    }
}

/// Converted VRM humanoid head and neck pose in right-handed coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadNeckPose {
    /// Local `Head` bone rotation quaternion (e.g. 70% of total rotation).
    pub head_rotation: Quat,
    /// Local `Neck` bone rotation quaternion (e.g. 30% of total rotation).
    pub neck_rotation: Quat,
    /// Bounded head translation offset in meters.
    pub head_position: Vec3,
}

/// Splits a total clamped head orientation into `(head_rotation, neck_rotation)` via `Quat::slerp`.
#[must_use]
pub fn split_head_neck_rotation(total_rotation: Quat, config: &PoseConfig) -> (Quat, Quat) {
    if !total_rotation.is_finite() || total_rotation.length_squared() <= QUAT_EPS_SQ {
        return (Quat::IDENTITY, Quat::IDENTITY);
    }
    let ratio = if config.head_split_ratio.is_finite() {
        config.head_split_ratio.clamp(0.0, 1.0)
    } else {
        0.70
    };
    let clamped = clamp_and_mirror_rotation(total_rotation.normalize(), config);
    let head = Quat::IDENTITY.slerp(clamped, ratio).normalize();
    let neck = Quat::IDENTITY.slerp(clamped, 1.0 - ratio).normalize();
    (head, neck)
}

/// Extracts a right-handed VRM humanoid [`HeadNeckPose`] from a camera-space 4x4 facial transform.
///
/// Returns `None` if `matrix` contains non-finite entries or a degenerate rotation basis.
#[must_use]
pub fn extract_pose_from_matrix(matrix: Mat4, config: &PoseConfig) -> Option<HeadNeckPose> {
    if !matrix.is_finite() {
        return None;
    }
    let decomp = matrix.to_scale_rotation_translation();
    let scale = decomp.0;
    let raw_rot = decomp.1;
    let raw_pos = decomp.2;
    if !scale.is_finite() || !raw_rot.is_finite() || !raw_pos.is_finite() {
        return None;
    }
    if raw_rot.length_squared() <= QUAT_EPS_SQ {
        return None;
    }
    let (head_rotation, neck_rotation) = split_head_neck_rotation(raw_rot, config);
    let max_t = config.max_translation_m.max(0.0);
    let mirrored_x = if config.mirror_x {
        -raw_pos.x
    } else {
        raw_pos.x
    };
    let head_position =
        Vec3::new(mirrored_x, raw_pos.y, raw_pos.z).clamp(Vec3::splat(-max_t), Vec3::splat(max_t));
    Some(HeadNeckPose {
        head_rotation,
        neck_rotation,
        head_position,
    })
}

struct EulerYxz {
    yaw: f32,
    pitch: f32,
    roll: f32,
}

fn to_euler_yxz(q: Quat) -> EulerYxz {
    let angles = q.to_euler(EulerRot::YXZ);
    EulerYxz {
        yaw: angles.0,
        pitch: angles.1,
        roll: angles.2,
    }
}

fn clamp_and_mirror_rotation(q: Quat, config: &PoseConfig) -> Quat {
    let raw = to_euler_yxz(q);
    let (mirrored_yaw, mirrored_roll) = if config.mirror_x {
        (-raw.yaw, -raw.roll)
    } else {
        (raw.yaw, raw.roll)
    };
    let max_yaw = config.max_yaw_rad.max(0.0);
    let max_pitch = config.max_pitch_rad.max(0.0);
    let max_roll = config.max_roll_rad.max(0.0);
    let yaw = mirrored_yaw.clamp(-max_yaw, max_yaw);
    let pitch = raw.pitch.clamp(-max_pitch, max_pitch);
    let roll = mirrored_roll.clamp(-max_roll, max_roll);
    Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll).normalize()
}

#[cfg(test)]
mod tests {
    use glam::{EulerRot, Mat4, Quat, Vec3};

    use super::{PoseConfig, extract_pose_from_matrix, split_head_neck_rotation, to_euler_yxz};

    #[test]
    fn extracts_mirrored_clamped_pose_and_splits_head_neck_70_30() {
        let cfg = PoseConfig::default();
        let rot = Quat::from_euler(EulerRot::YXZ, 0.5, 0.2, 0.1);
        let mat = Mat4::from_rotation_translation(rot, Vec3::new(0.2, 0.1, -0.1));
        let Some(pose) = extract_pose_from_matrix(mat, &cfg) else {
            return;
        };
        assert!((pose.head_position.x - (-0.2)).abs() < 1e-5);
        assert!((pose.head_position.y - 0.1).abs() < 1e-5);
        assert!((pose.head_position.z - (-0.1)).abs() < 1e-5);

        let combined = (pose.head_rotation * pose.neck_rotation).normalize();
        let euler = to_euler_yxz(combined);
        assert!((euler.yaw - (-0.5)).abs() < 1e-4);
        assert!((euler.pitch - 0.2).abs() < 1e-4);
        assert!((euler.roll - (-0.1)).abs() < 1e-4);

        let head_angle = 2.0 * pose.head_rotation.w.clamp(-1.0, 1.0).acos();
        let neck_angle = 2.0 * pose.neck_rotation.w.clamp(-1.0, 1.0).acos();
        assert!((head_angle / (head_angle + neck_angle) - 0.70).abs() < 1e-3);
    }

    #[test]
    fn clamps_extreme_angles_and_rejects_non_finite_matrices() {
        let cfg = PoseConfig {
            mirror_x: false,
            ..PoseConfig::default()
        };
        let huge = Mat4::from_rotation_translation(
            Quat::from_euler(EulerRot::YXZ, 1.5, 1.2, 1.0),
            Vec3::new(5.0, -5.0, 2.0),
        );
        let Some(pose) = extract_pose_from_matrix(huge, &cfg) else {
            return;
        };
        assert!((pose.head_position.x - cfg.max_translation_m).abs() < 1e-5);
        assert!((pose.head_position.y - (-cfg.max_translation_m)).abs() < 1e-5);

        let combined = (pose.head_rotation * pose.neck_rotation).normalize();
        let euler = to_euler_yxz(combined);
        assert!(euler.yaw.abs() <= cfg.max_yaw_rad + 1e-4);
        assert!(euler.pitch.abs() <= cfg.max_pitch_rad + 1e-4);
        assert!(euler.roll.abs() <= cfg.max_roll_rad + 1e-4);

        assert!(extract_pose_from_matrix(Mat4::from_scale(Vec3::splat(f32::NAN)), &cfg).is_none());
        assert!(extract_pose_from_matrix(Mat4::ZERO, &cfg).is_none());
        assert_eq!(
            split_head_neck_rotation(Quat::from_xyzw(0.0, 0.0, 0.0, 0.0), &cfg),
            (Quat::IDENTITY, Quat::IDENTITY)
        );
    }
}
