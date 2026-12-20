//! Deterministic asymmetric calibration VRM 1.0 generator for E2E visual angle & morph tests.

use serde_json::{Value, json};

use super::calibration_limbs::{
    HEAD_VISOR_QUADS, LEFT_ARM_QUADS, RIGHT_ARM_QUADS, calibration_joint_ibm, vec3_bounds,
};
use super::calibration_mesh::{
    BACK_QUADS, CalibQuad, FRONT_QUADS, HAIR_QUADS, LEFT_QUADS, RIGHT_QUADS,
    build_calibration_extensions, build_calibration_nodes_and_materials, front_morph_deltas,
};
use super::synth::pack_glb;

struct PrimRange {
    pos: usize,
    norm: usize,
    joints: usize,
    weights: usize,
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

    fn push_bytes(&mut self, bytes: &[u8], comp_type: u32, count: usize, ty: &str) -> usize {
        let off = self.bin.len();
        self.bin.extend_from_slice(bytes);
        let len = self.bin.len() - off;
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let bv = self.views.len();
        self.views
            .push(json!({ "buffer": 0, "byteOffset": off, "byteLength": len }));
        let id = self.accessors.len();
        self.accessors.push(json!({
            "bufferView": bv, "componentType": comp_type, "count": count, "type": ty
        }));
        id
    }

    fn push_indices(&mut self, indices: &[u16]) -> usize {
        let mut raw = Vec::with_capacity(indices.len() * 2);
        for &i in indices {
            raw.extend_from_slice(&i.to_le_bytes());
        }
        self.push_bytes(&raw, 5123, indices.len(), "SCALAR")
    }

    fn push_skin_attrs(&mut self, vert_count: usize, joint_slot: u8) -> (usize, usize) {
        let mut j_raw = Vec::with_capacity(vert_count * 4);
        let mut w_raw = Vec::with_capacity(vert_count * 16);
        for _ in 0..vert_count {
            j_raw.extend_from_slice(&[joint_slot, 0, 0, 0]);
            for w in [1.0_f32, 0.0, 0.0, 0.0] {
                w_raw.extend_from_slice(&w.to_le_bytes());
            }
        }
        let j = self.push_bytes(&j_raw, 5121, vert_count, "VEC4");
        let w = self.push_bytes(&w_raw, 5126, vert_count, "VEC4");
        (j, w)
    }

    fn push_ibms(&mut self) -> usize {
        let mut raw = Vec::with_capacity(10 * 64);
        for slot in 0..10_u8 {
            for col in calibration_joint_ibm(slot).to_cols_array() {
                raw.extend_from_slice(&col.to_le_bytes());
            }
        }
        self.push_bytes(&raw, 5126, 10, "MAT4")
    }

    fn push_quads(&mut self, quads: &[CalibQuad], mat: usize, joint_slot: u8) {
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
        let (joints, weights) = self.push_skin_attrs(pos.len(), joint_slot);
        let idx_acc = self.push_indices(&idx);
        let morphs = if mat == 0 {
            front_morph_deltas()
                .iter()
                .map(|d| self.push_vec3(d, true))
                .collect()
        } else {
            Vec::new()
        };
        self.prims.push(PrimRange {
            pos: pos_acc,
            norm: norm_acc,
            joints,
            weights,
            idx: idx_acc,
            mat,
            morphs,
        });
    }
}

/// Builds a deterministic asymmetric calibration VRM 1.0 `.glb` for visual angle & morph E2E tests.
#[must_use]
pub fn build_asymmetric_calibration_vrm() -> Vec<u8> {
    let mut b = GlbBuilder::new();
    b.push_quads(&FRONT_QUADS, 0, 0);
    b.push_quads(&LEFT_QUADS, 1, 0);
    b.push_quads(&RIGHT_QUADS, 2, 0);
    b.push_quads(&BACK_QUADS, 3, 0);
    b.push_quads(&HAIR_QUADS, 4, 4);
    b.push_quads(&LEFT_ARM_QUADS, 5, 5);
    b.push_quads(&RIGHT_ARM_QUADS, 5, 6);
    b.push_quads(&HEAD_VISOR_QUADS, 6, 4);
    let ibm_acc = b.push_ibms();
    let mut json_bytes = build_calibration_json(&b, ibm_acc).to_string().into_bytes();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    pack_glb(&json_bytes, &b.bin)
}

fn build_calibration_json(b: &GlbBuilder, ibm_acc: usize) -> Value {
    let primitives: Vec<Value> = b
        .prims
        .iter()
        .map(|p| {
            let mut prim = json!({
                "attributes": {
                    "POSITION": p.pos,
                    "NORMAL": p.norm,
                    "JOINTS_0": p.joints,
                    "WEIGHTS_0": p.weights
                },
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
    let (nodes, materials) = build_calibration_nodes_and_materials();
    json!({
        "asset": { "version": "2.0", "generator": "vstrem-calibration" },
        "scene": 0,
        "scenes": [{ "nodes": [0, 7] }],
        "nodes": nodes,
        "skins": [{ "joints": [0, 1, 2, 3, 4, 9, 10, 5, 6, 8], "inverseBindMatrices": ibm_acc }],
        "meshes": [{ "name": "CalibrationAvatar", "primitives": primitives }],
        "materials": materials,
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
        assert_eq!(asset.meshes.len(), 8);
        for morph in ["happy", "aa", "blinkLeft", "blinkRight"] {
            assert!(asset.metadata.available_morphs.contains(morph));
        }
        assert_eq!(asset.spring_chains.len(), 1);
        let morphs = &asset.meshes[0].morph_deltas;
        assert_eq!(morphs.len(), 4);
        assert!(morphs[0][1][0] > 0.0 && morphs[0][3][0] < 0.0);
        assert_eq!(asset.meshes[0].vertices[0].joints[0], 0);
        assert_eq!(asset.meshes[4].vertices[0].joints[0], 4);
        assert!(asset.skins[0][0].inverse_bind_matrix.w_axis.y.abs() < 1e-5);
        assert!((asset.skins[0][4].inverse_bind_matrix.w_axis.y + 0.62).abs() < 1e-5);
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
