//! Deterministic asymmetric calibration VRM 1.0 generator for E2E visual angle & morph tests.

use serde_json::{Value, json};

use super::calibration_mesh::{
    BACK_QUADS, CalibQuad, FRONT_QUADS, HAIR_QUADS, LEFT_QUADS, RIGHT_QUADS,
    build_calibration_extensions,
};
use super::synth::pack_glb;

struct PrimRange {
    pos: usize,
    norm: usize,
    idx: usize,
    mat: usize,
    morphs: Vec<usize>,
}

struct GlbBuilder {
    bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
    prims: Vec<PrimRange>,
}

impl GlbBuilder {
    const fn new() -> Self {
        Self {
            bin: Vec::new(),
            views: Vec::new(),
            accessors: Vec::new(),
            prims: Vec::new(),
        }
    }

    fn push_vec3(&mut self, items: &[[f32; 3]], with_bounds: bool) -> usize {
        let off = self.bin.len();
        for item in items {
            for val in item {
                self.bin.extend_from_slice(&val.to_le_bytes());
            }
        }
        let bv = self.views.len();
        self.views
            .push(json!({ "buffer": 0, "byteOffset": off, "byteLength": self.bin.len() - off }));
        let mut acc = json!({
            "bufferView": bv, "componentType": 5126, "count": items.len(), "type": "VEC3"
        });
        if with_bounds && let Some((mn, mx)) = vec3_bounds(items) {
            acc["min"] = json!(mn);
            acc["max"] = json!(mx);
        }
        let id = self.accessors.len();
        self.accessors.push(acc);
        id
    }

    fn push_indices(&mut self, indices: &[u16]) -> usize {
        let off = self.bin.len();
        for &i in indices {
            self.bin.extend_from_slice(&i.to_le_bytes());
        }
        let len = self.bin.len() - off;
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let bv = self.views.len();
        self.views
            .push(json!({ "buffer": 0, "byteOffset": off, "byteLength": len }));
        let id = self.accessors.len();
        self.accessors.push(json!({
            "bufferView": bv, "componentType": 5123, "count": indices.len(), "type": "SCALAR"
        }));
        id
    }

    fn push_quads(&mut self, quads: &[CalibQuad], mat: usize) {
        let mut pos = Vec::with_capacity(quads.len() * 4);
        let mut norm = Vec::with_capacity(quads.len() * 4);
        let mut idx = Vec::with_capacity(quads.len() * 6);
        for (q_i, quad) in quads.iter().enumerate() {
            let base = u16::try_from(q_i * 4).unwrap_or(0);
            pos.extend_from_slice(&quad.verts);
            norm.extend_from_slice(&[quad.normal; 4]);
            idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        let pos_acc = self.push_vec3(&pos, true);
        let norm_acc = self.push_vec3(&norm, false);
        let idx_acc = self.push_indices(&idx);
        let morphs = if mat == 0 {
            self.push_front_morphs()
        } else {
            Vec::new()
        };
        self.prims.push(PrimRange {
            pos: pos_acc,
            norm: norm_acc,
            idx: idx_acc,
            mat,
            morphs,
        });
    }

    fn push_front_morphs(&mut self) -> Vec<usize> {
        let sets: [[[f32; 3]; 4]; 4] = [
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
        sets.iter().map(|d| self.push_vec3(d, true)).collect()
    }
}

fn vec3_bounds(items: &[[f32; 3]]) -> Option<([f32; 3], [f32; 3])> {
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

/// Builds a deterministic asymmetric calibration VRM 1.0 `.glb` for visual angle & morph E2E tests.
#[must_use]
pub fn build_asymmetric_calibration_vrm() -> Vec<u8> {
    let mut b = GlbBuilder::new();
    b.push_quads(&FRONT_QUADS, 0);
    b.push_quads(&LEFT_QUADS, 1);
    b.push_quads(&RIGHT_QUADS, 2);
    b.push_quads(&BACK_QUADS, 3);
    b.push_quads(&HAIR_QUADS, 4);
    let mut json_bytes = build_calibration_json(&b).to_string().into_bytes();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    pack_glb(&json_bytes, &b.bin)
}

fn build_calibration_json(b: &GlbBuilder) -> Value {
    let primitives: Vec<Value> = b
        .prims
        .iter()
        .map(|p| {
            let mut prim = json!({
                "attributes": { "POSITION": p.pos, "NORMAL": p.norm },
                "indices": p.idx,
                "material": p.mat
            });
            if !p.morphs.is_empty() {
                prim["targets"] =
                    Value::Array(p.morphs.iter().map(|&a| json!({ "POSITION": a })).collect());
            }
            prim
        })
        .collect();
    json!({
        "asset": { "version": "2.0", "generator": "vstrem-calibration" },
        "scene": 0,
        "scenes": [{ "nodes": [0, 7] }],
        "nodes": [
            { "name": "Hips", "translation": [0.0, 0.9, 0.0], "children": [1] },
            { "name": "Spine", "translation": [0.0, 0.15, 0.0], "children": [2] },
            { "name": "Chest", "translation": [0.0, 0.2, 0.0], "children": [3, 5, 6] },
            { "name": "Neck", "translation": [0.0, 0.15, 0.0], "children": [4] },
            { "name": "Head", "translation": [0.0, 0.12, 0.0], "children": [8] },
            { "name": "LeftHand", "translation": [-0.35, -0.1, 0.1] },
            { "name": "RightHand", "translation": [0.35, -0.1, 0.1] },
            { "name": "BodyMesh", "mesh": 0, "skin": 0 },
            { "name": "HairTip", "translation": [0.0, 0.22, 0.0] }
        ],
        "skins": [{ "joints": [0, 1, 2, 3, 4, 5, 6, 8] }],
        "meshes": [{ "name": "CalibrationAvatar", "primitives": primitives }],
        "materials": [
            { "name": "FrontGray", "pbrMetallicRoughness": { "baseColorFactor": [0.55, 0.55, 0.55, 1.0] } },
            { "name": "LeftRed", "pbrMetallicRoughness": { "baseColorFactor": [0.95, 0.04, 0.04, 1.0] } },
            { "name": "RightBlue", "pbrMetallicRoughness": { "baseColorFactor": [0.04, 0.10, 0.95, 1.0] } },
            { "name": "BackYellow", "pbrMetallicRoughness": { "baseColorFactor": [0.96, 0.90, 0.04, 1.0] } },
            { "name": "TopCyanHair", "pbrMetallicRoughness": { "baseColorFactor": [0.04, 0.88, 0.95, 1.0] } }
        ],
        "buffers": [{ "byteLength": b.bin.len() }],
        "bufferViews": b.views,
        "accessors": b.accessors,
        "extensionsUsed": ["VRMC_vrm", "VRMC_springBone"],
        "extensions": build_calibration_extensions()
    })
}

#[cfg(test)]
mod tests {
    use super::{GlbBuilder, build_asymmetric_calibration_vrm, vec3_bounds};
    use crate::error::VrmError;
    use crate::loader::load_vrm_bytes;

    #[test]
    fn calibration_vrm_loads_five_colored_primitives_and_four_morphs() -> Result<(), VrmError> {
        let bytes = build_asymmetric_calibration_vrm();
        let json_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
        assert_eq!(json_len % 4, 0);
        let asset = load_vrm_bytes(&bytes)?;
        assert_eq!(asset.metadata.name, "AsymmetricCalibrationVrm");
        assert_eq!(asset.meshes.len(), 5);
        for morph in ["happy", "aa", "blinkLeft", "blinkRight"] {
            assert!(asset.metadata.available_morphs.contains(morph));
        }
        assert_eq!(asset.spring_chains.len(), 1);
        let morphs = &asset.meshes[0].morph_deltas;
        assert_eq!(morphs.len(), 4);
        assert!(morphs[0][3][0] < 0.0);
        assert!(morphs[1][0][1] < 0.0 && morphs[1][1][1] < 0.0);
        assert!(morphs[2][2][1] < 0.0 && morphs[3][3][1] < 0.0);
        assert_eq!(
            asset.meshes[1].indices,
            vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]
        );
        assert_eq!(
            vec3_bounds(&[[-0.2, 0.15, 0.2], [0.2, 0.75, -0.2]]),
            Some(([-0.2, 0.15, -0.2], [0.2, 0.75, 0.2]))
        );
        assert_eq!(vec3_bounds(&[]), None);
        let mut gb = GlbBuilder::new();
        assert_eq!(gb.push_indices(&[0, 1, 2]), 0);
        assert_eq!(gb.bin.len(), 8);
        assert_eq!(gb.views[0]["byteLength"], 6);
        Ok(())
    }
}
