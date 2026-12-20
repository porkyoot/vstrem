//! Static asymmetric calibration VRM geometry quads and VRM 1.0 extension metadata.

use serde_json::{Value, json};

/// Axis-aligned calibration quad with 4 vertices and a shared outward face normal.
#[derive(Debug, Clone, Copy)]
pub struct CalibQuad {
    /// Four quad corners in Hips-local space (`Hips` is at `y = +0.90`).
    pub verts: [[f32; 3]; 4],
    /// Outward surface normal.
    pub normal: [f32; 3],
}

/// Front neutral light-gray (`L* ≈ 78`) torso/face quad.
pub const FRONT_QUADS: [CalibQuad; 1] = [CalibQuad {
    verts: [
        [-0.20, 0.15, 0.20],
        [0.20, 0.15, 0.20],
        [0.20, 0.75, 0.20],
        [-0.20, 0.75, 0.20],
    ],
    normal: [0.0, 0.0, 1.0],
}];

/// Left vivid Red marker (`-X` side panel + symmetric front-left wing).
pub const LEFT_QUADS: [CalibQuad; 2] = [
    CalibQuad {
        verts: [
            [-0.20, 0.15, -0.20],
            [-0.20, 0.15, 0.20],
            [-0.20, 0.75, 0.20],
            [-0.20, 0.75, -0.20],
        ],
        normal: [-1.0, 0.0, 0.0],
    },
    CalibQuad {
        verts: [
            [-0.28, 0.25, 0.202],
            [-0.16, 0.25, 0.202],
            [-0.16, 0.65, 0.202],
            [-0.28, 0.65, 0.202],
        ],
        normal: [0.0, 0.0, 1.0],
    },
];

/// Right vivid Blue marker (`+X` side panel + symmetric front-right wing).
pub const RIGHT_QUADS: [CalibQuad; 2] = [
    CalibQuad {
        verts: [
            [0.20, 0.15, 0.20],
            [0.20, 0.15, -0.20],
            [0.20, 0.75, -0.20],
            [0.20, 0.75, 0.20],
        ],
        normal: [1.0, 0.0, 0.0],
    },
    CalibQuad {
        verts: [
            [0.16, 0.25, 0.202],
            [0.28, 0.25, 0.202],
            [0.28, 0.65, 0.202],
            [0.16, 0.65, 0.202],
        ],
        normal: [0.0, 0.0, 1.0],
    },
];

/// Back vivid Yellow marker (`-Z` panel, occluded at `yaw = 0°`, visible at `yaw = 180°`).
pub const BACK_QUADS: [CalibQuad; 1] = [CalibQuad {
    verts: [
        [0.20, 0.15, -0.20],
        [-0.20, 0.15, -0.20],
        [-0.20, 0.75, -0.20],
        [0.20, 0.75, -0.20],
    ],
    normal: [0.0, 0.0, -1.0],
}];

/// Top `SpringBone` vivid Cyan hair crest (front + back faces).
pub const HAIR_QUADS: [CalibQuad; 2] = [
    CalibQuad {
        verts: [
            [-0.09, 0.75, 0.02],
            [0.09, 0.75, 0.02],
            [0.05, 0.92, 0.02],
            [-0.05, 0.92, 0.02],
        ],
        normal: [0.0, 0.0, 1.0],
    },
    CalibQuad {
        verts: [
            [0.09, 0.75, -0.02],
            [-0.09, 0.75, -0.02],
            [-0.05, 0.92, -0.02],
            [0.05, 0.92, -0.02],
        ],
        normal: [0.0, 0.0, -1.0],
    },
];

/// Builds `VRMC_vrm` + `VRMC_springBone` JSON extensions for the asymmetric calibration VRM.
#[must_use]
pub fn build_calibration_extensions() -> Value {
    json!({
        "VRMC_vrm": {
            "specVersion": "1.0",
            "meta": { "name": "AsymmetricCalibrationVrm" },
            "humanoid": {
                "humanBones": {
                    "hips": { "node": 0 }, "spine": { "node": 1 }, "chest": { "node": 2 },
                    "neck": { "node": 3 }, "head": { "node": 4 },
                    "leftHand": { "node": 5 }, "rightHand": { "node": 6 }
                }
            },
            "expressions": {
                "preset": {
                    "happy": { "morphTargetBinds": [{ "node": 7, "index": 0, "weight": 1.0 }] },
                    "aa": { "morphTargetBinds": [{ "node": 7, "index": 1, "weight": 1.0 }] },
                    "blinkLeft": { "morphTargetBinds": [{ "node": 7, "index": 2, "weight": 1.0 }] },
                    "blinkRight": { "morphTargetBinds": [{ "node": 7, "index": 3, "weight": 1.0 }] }
                }
            }
        },
        "VRMC_springBone": {
            "specVersion": "1.0",
            "springs": [{
                "name": "TopHairLock",
                "joints": [
                    { "node": 4, "stiffness": 0.6, "dragForce": 0.4, "gravityPower": 0.15 },
                    { "node": 8, "stiffness": 0.6, "dragForce": 0.4, "gravityPower": 0.15 }
                ]
            }]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{BACK_QUADS, FRONT_QUADS, HAIR_QUADS, LEFT_QUADS, RIGHT_QUADS};

    #[test]
    fn calibration_quads_enforce_exact_asymmetric_signs_and_normals() {
        for q in FRONT_QUADS
            .iter()
            .chain(LEFT_QUADS.iter())
            .chain(RIGHT_QUADS.iter())
            .chain(BACK_QUADS.iter())
            .chain(HAIR_QUADS.iter())
        {
            let len_sq: f32 = q.normal.iter().map(|v| v * v).sum();
            assert!((len_sq - 1.0).abs() < 1e-5);
        }
        assert!(FRONT_QUADS[0].verts[0][0] < 0.0 && FRONT_QUADS[0].verts[3][0] < 0.0);
        assert!(LEFT_QUADS[0].normal[0] < 0.0);
        assert!(LEFT_QUADS[0].verts.iter().all(|v| v[0] < 0.0));
        assert!(LEFT_QUADS[0].verts[0][2] < 0.0 && LEFT_QUADS[0].verts[3][2] < 0.0);
        assert!(LEFT_QUADS[1].verts.iter().all(|v| v[0] < 0.0));
        assert!(RIGHT_QUADS[0].verts[1][2] < 0.0 && RIGHT_QUADS[0].verts[2][2] < 0.0);
        assert!(BACK_QUADS[0].normal[2] < 0.0);
        assert!(BACK_QUADS[0].verts.iter().all(|v| v[2] < 0.0));
        assert!(BACK_QUADS[0].verts[1][0] < 0.0 && BACK_QUADS[0].verts[2][0] < 0.0);
        assert!(HAIR_QUADS[0].verts[0][0] < 0.0 && HAIR_QUADS[0].verts[3][0] < 0.0);
        assert!(HAIR_QUADS[1].normal[2] < 0.0);
        assert!(HAIR_QUADS[1].verts.iter().all(|v| v[2] < 0.0));
        assert!(HAIR_QUADS[1].verts[1][0] < 0.0 && HAIR_QUADS[1].verts[2][0] < 0.0);
    }
}
