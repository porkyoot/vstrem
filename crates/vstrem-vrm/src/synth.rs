//! Synthetic minimal valid VRM 1.0 GLB generator for deterministic E2E & headless GPU tests.

use serde_json::{Value, json};

struct SynthOffsets {
    bin_len: usize,
    pos_off: usize,
    norm_off: usize,
    idx_off: usize,
    m0_off: usize,
    m1_off: usize,
}

/// Builds a valid minimal VRM 1.0 binary `.glb` containing:
/// - Humanoid skeleton (`Hips`, `Spine`, `Chest`, `Neck`, `Head`, `LeftHand`, `RightHand`, hair tip)
/// - Skinned 3D triangle mesh with 2 morph targets (`happy`, `blinkLeft`)
/// - `VRMC_vrm` and `VRMC_springBone` extensions
#[must_use]
pub fn build_synthetic_vrm_glb() -> Vec<u8> {
    let (bin, offsets) = build_binary_chunk();
    let mut json_bytes = build_synthetic_vrm_json(&offsets).to_string().into_bytes();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    pack_glb(&json_bytes, &bin)
}

fn build_binary_chunk() -> (Vec<u8>, SynthOffsets) {
    let mut bin = Vec::new();
    let pos_off = push_vec3_slice(
        &mut bin,
        &[[0.0, 1.0, 0.0], [0.4, 1.7, 0.0], [-0.4, 1.7, 0.0]],
    );
    let norm_off = push_vec3_slice(&mut bin, &[[0.0, 0.0, 1.0]; 3]);
    let idx_off = bin.len();
    for i in [0_u16, 1, 2] {
        bin.extend_from_slice(&i.to_le_bytes());
    }
    bin.extend_from_slice(&[0_u8, 0]);
    let m0_off = push_vec3_slice(
        &mut bin,
        &[[0.0, 0.02, 0.0], [0.05, 0.04, 0.0], [-0.05, 0.04, 0.0]],
    );
    let m1_off = push_vec3_slice(
        &mut bin,
        &[[0.0, 0.0, 0.0], [0.0, -0.03, 0.0], [0.0, 0.0, 0.0]],
    );
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let offsets = SynthOffsets {
        bin_len: bin.len(),
        pos_off,
        norm_off,
        idx_off,
        m0_off,
        m1_off,
    };
    (bin, offsets)
}

fn push_vec3_slice(bin: &mut Vec<u8>, items: &[[f32; 3]]) -> usize {
    let off = bin.len();
    for item in items {
        for val in item {
            bin.extend_from_slice(&val.to_le_bytes());
        }
    }
    off
}

pub(crate) fn pack_glb(json_bytes: &[u8], bin: &[u8]) -> Vec<u8> {
    let json_len = u32::try_from(json_bytes.len()).unwrap_or(0);
    let bin_len = u32::try_from(bin.len()).unwrap_or(0);
    let total_len = 12_u32
        .saturating_add(8)
        .saturating_add(json_len)
        .saturating_add(8)
        .saturating_add(bin_len);
    let mut glb = Vec::with_capacity(usize::try_from(total_len).unwrap_or(0));
    glb.extend_from_slice(b"glTF");
    glb.extend_from_slice(&2_u32.to_le_bytes());
    glb.extend_from_slice(&total_len.to_le_bytes());
    glb.extend_from_slice(&json_len.to_le_bytes());
    glb.extend_from_slice(&0x4E4F_534A_u32.to_le_bytes());
    glb.extend_from_slice(json_bytes);
    glb.extend_from_slice(&bin_len.to_le_bytes());
    glb.extend_from_slice(&0x004E_4942_u32.to_le_bytes());
    glb.extend_from_slice(bin);
    glb
}

fn build_synthetic_vrm_json(off: &SynthOffsets) -> Value {
    json!({
        "asset": { "version": "2.0", "generator": "vstrem-synth" },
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
            { "name": "HairTip", "translation": [0.0, -0.2, -0.15] }
        ],
        "skins": [{ "joints": [0, 1, 2, 3, 4, 5, 6, 8] }],
        "meshes": [{
            "name": "AvatarMesh",
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1 },
                "indices": 2,
                "material": 0,
                "targets": [{ "POSITION": 3 }, { "POSITION": 4 }]
            }]
        }],
        "materials": [{
            "name": "MToonSynthetic",
            "pbrMetallicRoughness": { "baseColorFactor": [0.75, 0.82, 0.92, 1.0] }
        }],
        "buffers": [{ "byteLength": off.bin_len }],
        "bufferViews": [
            { "buffer": 0, "byteOffset": off.pos_off, "byteLength": 36 },
            { "buffer": 0, "byteOffset": off.norm_off, "byteLength": 36 },
            { "buffer": 0, "byteOffset": off.idx_off, "byteLength": 6 },
            { "buffer": 0, "byteOffset": off.m0_off, "byteLength": 36 },
            { "buffer": 0, "byteOffset": off.m1_off, "byteLength": 36 }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [-0.4, 1.0, 0.0], "max": [0.4, 1.7, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 3, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5123, "count": 3, "type": "SCALAR" },
            { "bufferView": 3, "componentType": 5126, "count": 3, "type": "VEC3", "min": [-0.05, 0.02, 0.0], "max": [0.05, 0.04, 0.0] },
            { "bufferView": 4, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0.0, -0.03, 0.0], "max": [0.0, 0.0, 0.0] }
        ],
        "extensionsUsed": ["VRMC_vrm", "VRMC_springBone"],
        "extensions": build_vrm_extensions_json()
    })
}

fn build_vrm_extensions_json() -> Value {
    json!({
        "VRMC_vrm": {
            "specVersion": "1.0",
            "meta": { "name": "SyntheticTestVrm" },
            "humanoid": {
                "humanBones": {
                    "hips": { "node": 0 },
                    "spine": { "node": 1 },
                    "chest": { "node": 2 },
                    "neck": { "node": 3 },
                    "head": { "node": 4 },
                    "leftHand": { "node": 5 },
                    "rightHand": { "node": 6 }
                }
            },
            "expressions": {
                "preset": {
                    "happy": { "morphTargetBinds": [{ "node": 7, "index": 0, "weight": 1.0 }] },
                    "blinkLeft": { "morphTargetBinds": [{ "node": 7, "index": 1, "weight": 1.0 }] }
                }
            }
        },
        "VRMC_springBone": {
            "specVersion": "1.0",
            "springs": [{
                "name": "HairBack",
                "joints": [
                    { "node": 4, "stiffness": 0.6, "dragForce": 0.4, "gravityPower": 0.2 },
                    { "node": 8, "stiffness": 0.6, "dragForce": 0.4, "gravityPower": 0.2 }
                ]
            }]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::build_synthetic_vrm_glb;

    #[test]
    fn synthetic_glb_has_valid_gltf2_header() {
        let glb = build_synthetic_vrm_glb();
        assert!(glb.len() > 20);
        assert_eq!(&glb[0..4], b"glTF");
        assert_eq!(u32::from_le_bytes([glb[4], glb[5], glb[6], glb[7]]), 2);
        let json_len = u32::from_le_bytes([glb[12], glb[13], glb[14], glb[15]]);
        assert_eq!(json_len % 4, 0);
        let bin_off = 20 + usize::try_from(json_len).unwrap_or(0);
        let bin_len = u32::from_le_bytes([
            glb[bin_off],
            glb[bin_off + 1],
            glb[bin_off + 2],
            glb[bin_off + 3],
        ]);
        assert_eq!(bin_len % 4, 0);
    }
}
