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

/// Front neutral light-gray (`L* ≈ 78`) beveled torso/face quads (left `-X` & right `+X` facets).
pub const FRONT_QUADS: [CalibQuad; 2] = [
    CalibQuad {
        verts: [
            [-0.20, 0.15, 0.17],
            [0.00, 0.15, 0.24],
            [0.00, 0.75, 0.24],
            [-0.20, 0.75, 0.17],
        ],
        normal: [-0.5, 0.0, 0.866_025_4],
    },
    CalibQuad {
        verts: [
            [0.00, 0.15, 0.24],
            [0.20, 0.15, 0.17],
            [0.20, 0.75, 0.17],
            [0.00, 0.75, 0.24],
        ],
        normal: [0.5, 0.0, 0.866_025_4],
    },
];

/// Builds morph position deltas for the 8 vertices of [`FRONT_QUADS`] (`happy`, `aa`, `blinkLeft`, `blinkRight`).
#[must_use]
pub fn front_morph_deltas() -> [[[f32; 3]; 8]; 4] {
    let base: [[[f32; 3]; 4]; 4] = [
        [
            [0.0, 0.02, 0.0],
            [0.04, 0.04, 0.0],
            [0.04, 0.04, 0.0],
            [-0.04, 0.04, 0.0],
        ],
        [
            [0.0, -0.05, 0.0],
            [0.0, -0.05, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ],
        [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, -0.03, 0.0],
            [0.0, 0.0, 0.0],
        ],
        [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, -0.03, 0.0],
        ],
    ];
    base.map(|q| [q[0], q[1], q[2], q[3], q[0], q[1], q[2], q[3]])
}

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

/// Builds `nodes` and `materials` glTF JSON arrays for the asymmetric calibration VRM.
#[must_use]
pub fn build_calibration_nodes_and_materials() -> (Value, Value) {
    let nodes = json!([
        { "name": "Hips", "translation": [0.0, 0.9, 0.0], "children": [1] },
        { "name": "Spine", "translation": [0.0, 0.15, 0.0], "children": [2] },
        { "name": "Chest", "translation": [0.0, 0.2, 0.0], "children": [3, 5, 6] },
        { "name": "Neck", "translation": [0.0, 0.15, 0.0], "children": [4] },
        { "name": "Head", "translation": [0.0, 0.12, 0.0], "children": [8] },
        { "name": "LeftHand", "translation": [-0.35, -0.1, 0.1] },
        { "name": "RightHand", "translation": [0.35, -0.1, 0.1] },
        { "name": "BodyMesh", "mesh": 0, "skin": 0 },
        { "name": "HairTip", "translation": [0.0, 0.22, 0.0] }
    ]);
    let materials = json!([
        { "name": "FrontGray", "pbrMetallicRoughness": { "baseColorFactor": [0.55, 0.55, 0.55, 1.0] } },
        { "name": "LeftRed", "pbrMetallicRoughness": { "baseColorFactor": [0.95, 0.04, 0.04, 1.0] } },
        { "name": "RightBlue", "pbrMetallicRoughness": { "baseColorFactor": [0.04, 0.10, 0.95, 1.0] } },
        { "name": "BackYellow", "pbrMetallicRoughness": { "baseColorFactor": [0.96, 0.90, 0.04, 1.0] } },
        { "name": "TopCyanHair", "pbrMetallicRoughness": { "baseColorFactor": [0.04, 0.88, 0.95, 1.0] } }
    ]);
    (nodes, materials)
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
        assert!(FRONT_QUADS[0].normal[0] < 0.0 && FRONT_QUADS[1].normal[0] > 0.0);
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
