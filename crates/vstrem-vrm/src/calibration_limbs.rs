//! Symmetric arm quads, head yaw visor marker, and IBM offsets for the calibration VRM.

use glam::{Mat4, Vec3};

use super::calibration_mesh::CalibQuad;

/// Left upper-arm neutral gray quad (`-X` side, skinned to `LeftUpperArm` joint slot `5`).
pub const LEFT_ARM_QUADS: [CalibQuad; 2] = [
    CalibQuad {
        verts: [
            [-0.48, 0.38, 0.05],
            [-0.22, 0.38, 0.05],
            [-0.22, 0.48, 0.05],
            [-0.48, 0.48, 0.05],
        ],
        normal: [0.0, 0.0, 1.0],
    },
    CalibQuad {
        verts: [
            [-0.22, 0.38, -0.05],
            [-0.48, 0.38, -0.05],
            [-0.48, 0.48, -0.05],
            [-0.22, 0.48, -0.05],
        ],
        normal: [0.0, 0.0, -1.0],
    },
];

/// Right upper-arm neutral gray quad (`+X` side, skinned to `RightUpperArm` joint slot `6`).
pub const RIGHT_ARM_QUADS: [CalibQuad; 2] = [
    CalibQuad {
        verts: [
            [0.22, 0.38, 0.05],
            [0.48, 0.38, 0.05],
            [0.48, 0.48, 0.05],
            [0.22, 0.48, 0.05],
        ],
        normal: [0.0, 0.0, 1.0],
    },
    CalibQuad {
        verts: [
            [0.48, 0.38, -0.05],
            [0.22, 0.38, -0.05],
            [0.22, 0.48, -0.05],
            [0.48, 0.48, -0.05],
        ],
        normal: [0.0, 0.0, -1.0],
    },
];

/// Front protruding magenta head-yaw visor marker skinned to `Head` (joint slot `4`).
pub const HEAD_VISOR_QUADS: [CalibQuad; 1] = [CalibQuad {
    verts: [
        [-0.05, 0.67, 0.27],
        [0.05, 0.67, 0.27],
        [0.05, 0.74, 0.27],
        [-0.05, 0.74, 0.27],
    ],
    normal: [0.0, 0.0, 1.0],
}];

/// Returns the inverse bind matrix for calibration skin joint slot `0..10`.
#[must_use]
pub fn calibration_joint_ibm(slot: u8) -> Mat4 {
    match slot {
        4 => Mat4::from_translation(Vec3::new(0.0, -0.62, 0.0)),
        5 => Mat4::from_translation(Vec3::new(0.22, -0.43, 0.0)),
        6 => Mat4::from_translation(Vec3::new(-0.22, -0.43, 0.0)),
        _ => Mat4::IDENTITY,
    }
}

/// Computes axis-aligned `(min, max)` bounds for a non-empty `Vec3` slice.
#[must_use]
pub fn vec3_bounds(items: &[[f32; 3]]) -> Option<([f32; 3], [f32; 3])> {
    let first = *items.first()?;
    let (mut mn, mut mx) = (first, first);
    for p in items.iter().skip(1) {
        for c in 0..3 {
            mn[c] = mn[c].min(p[c]);
            mx[c] = mx[c].max(p[c]);
        }
    }
    Some((mn, mx))
}

#[cfg(test)]
mod tests {
    use super::{HEAD_VISOR_QUADS, LEFT_ARM_QUADS, RIGHT_ARM_QUADS, calibration_joint_ibm};

    #[test]
    fn arm_quads_are_sagittally_symmetric_and_ibms_match_rest_pivots() {
        for (l, r) in LEFT_ARM_QUADS.iter().zip(RIGHT_ARM_QUADS.iter()) {
            assert!(l.verts.iter().all(|v| v[0] < 0.0));
            assert!(r.verts.iter().all(|v| v[0] > 0.0));
            assert!((l.verts[0][1] - r.verts[0][1]).abs() < 1e-6);
        }
        assert!(
            LEFT_ARM_QUADS[1].normal[2] < 0.0 && LEFT_ARM_QUADS[1].verts.iter().all(|v| v[2] < 0.0)
        );
        assert!(
            RIGHT_ARM_QUADS[1].normal[2] < 0.0
                && RIGHT_ARM_QUADS[1].verts.iter().all(|v| v[2] < 0.0)
        );
        assert!(HEAD_VISOR_QUADS[0].verts.iter().all(|v| v[2] > 0.25));
        assert!(HEAD_VISOR_QUADS[0].verts[0][0] < 0.0 && HEAD_VISOR_QUADS[0].verts[3][0] < 0.0);
        assert!((calibration_joint_ibm(4).w_axis.y + 0.62).abs() < 1e-5);
        assert!((calibration_joint_ibm(5).w_axis.x - 0.22).abs() < 1e-5);
        assert!((calibration_joint_ibm(5).w_axis.y + 0.43).abs() < 1e-5);
        assert!((calibration_joint_ibm(6).w_axis.x + 0.22).abs() < 1e-5);
        assert!((calibration_joint_ibm(6).w_axis.y + 0.43).abs() < 1e-5);
        assert!(calibration_joint_ibm(0).w_axis.x.abs() < 1e-5);
    }
}
