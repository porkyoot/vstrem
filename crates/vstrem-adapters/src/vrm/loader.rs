//! glTF 2.0 / GLB VRM 0.x & 1.0 asset loader extracting meshes, skins, textures, morphs, and nodes.

use std::collections::BTreeMap;
use std::path::Path;

use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

use super::mesh_read::{decode_image_to_rgba8, read_primitive_vertices};
use super::parse_ext::parse_vrm_extensions;
use super::types::{LoadedVrmAsset, VrmMesh, VrmNode, VrmSkinJoint};
use crate::error::AdapterError;

/// Loads a `.vrm` file from disk and parses its glTF geometry, skins, textures, morphs, and VRM metadata.
///
/// # Errors
///
/// Returns [`AdapterError::VrmIo`] on filesystem errors or [`AdapterError::VrmParse`] if the file
/// is not a valid VRM 0.x / 1.0 glTF container.
pub fn load_vrm_file(path: &Path) -> Result<LoadedVrmAsset, AdapterError> {
    let bytes = std::fs::read(path).map_err(|source| AdapterError::VrmIo {
        path: path.display().to_string(),
        source,
    })?;
    load_vrm_bytes(&bytes)
}

/// Loads a `.vrm` binary GLB or glTF JSON buffer from memory.
///
/// # Errors
///
/// Returns [`AdapterError::VrmParse`] if the bytes cannot be parsed as glTF 2.0 or lack VRM metadata.
pub fn load_vrm_bytes(bytes: &[u8]) -> Result<LoadedVrmAsset, AdapterError> {
    let root_json = extract_gltf_root_json(bytes)?;
    let parsed_ext = parse_vrm_extensions(&root_json)?;
    let imported = gltf::import_slice(bytes)
        .map_err(|e| AdapterError::VrmParse(format!("glTF buffer import: {e}")))?;

    let nodes = extract_nodes(&imported.0);
    let skins = extract_all_skins(&imported.0, &imported.1);
    let meshes = extract_meshes(&imported.0, &imported.1, &imported.2);

    Ok(LoadedVrmAsset {
        metadata: parsed_ext.metadata,
        nodes,
        humanoid_node_map: parsed_ext.humanoid_node_map,
        skins,
        meshes,
        expression_bindings: parsed_ext.expression_bindings,
        spring_chains: parsed_ext.spring_joint_chains,
    })
}

fn extract_gltf_root_json(bytes: &[u8]) -> Result<Value, AdapterError> {
    if bytes.len() >= 20 && &bytes[0..4] == b"glTF" {
        let json_len = usize::try_from(u32::from_le_bytes([
            bytes[12], bytes[13], bytes[14], bytes[15],
        ]))
        .map_err(|_| AdapterError::VrmParse("GLB JSON chunk length overflow".to_owned()))?;
        let end = 20_usize
            .checked_add(json_len)
            .filter(|&e| e <= bytes.len())
            .ok_or_else(|| AdapterError::VrmParse("truncated GLB JSON chunk".to_owned()))?;
        serde_json::from_slice(&bytes[20..end])
            .map_err(|e| AdapterError::VrmParse(format!("GLB JSON parse: {e}")))
    } else {
        serde_json::from_slice(bytes)
            .map_err(|e| AdapterError::VrmParse(format!("glTF JSON parse: {e}")))
    }
}

fn extract_nodes(document: &gltf::Document) -> Vec<VrmNode> {
    let mut nodes: Vec<VrmNode> = document
        .nodes()
        .map(|node| {
            let trs = node.transform().decomposed();
            VrmNode {
                name: node
                    .name()
                    .map_or_else(|| format!("node_{}", node.index()), ToOwned::to_owned),
                parent: None,
                translation: Vec3::from_array(trs.0),
                rotation: Quat::from_array(trs.1).normalize(),
                scale: Vec3::from_array(trs.2),
            }
        })
        .collect();
    for node in document.nodes() {
        let parent_idx = node.index();
        for child in node.children() {
            if let Some(entry) = nodes.get_mut(child.index()) {
                entry.parent = Some(parent_idx);
            }
        }
    }
    nodes
}

fn extract_all_skins(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
) -> Vec<Vec<VrmSkinJoint>> {
    document
        .skins()
        .map(|skin| {
            let reader = skin.reader(|buf| buffers.get(buf.index()).map(|d| d.0.as_slice()));
            let ibms: Vec<Mat4> = reader
                .read_inverse_bind_matrices()
                .map_or_else(Vec::new, |iter| {
                    iter.map(|cols| Mat4::from_cols_array_2d(&cols)).collect()
                });
            skin.joints()
                .enumerate()
                .map(|(i, joint)| VrmSkinJoint {
                    node_index: joint.index(),
                    inverse_bind_matrix: ibms.get(i).copied().unwrap_or(Mat4::IDENTITY),
                })
                .collect()
        })
        .collect()
}

struct MeshBinding {
    mesh: usize,
    node: Option<usize>,
    skin: Option<usize>,
}

fn extract_meshes(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data],
) -> Vec<VrmMesh> {
    let mut mesh_to_node_skin: BTreeMap<usize, (usize, Option<usize>)> = BTreeMap::new();
    for node in document.nodes() {
        if let Some(mesh) = node.mesh() {
            mesh_to_node_skin
                .entry(mesh.index())
                .or_insert_with(|| (node.index(), node.skin().map(|s| s.index())));
        }
    }
    let mut out = Vec::new();
    for mesh in document.meshes() {
        let link = mesh_to_node_skin.get(&mesh.index()).copied();
        let binding = MeshBinding {
            mesh: mesh.index(),
            node: link.map(|v| v.0),
            skin: link.and_then(|v| v.1),
        };
        for prim in mesh.primitives() {
            if let Some(extracted) = extract_primitive(&binding, &prim, buffers, images) {
                out.push(extracted);
            }
        }
    }
    out
}

fn extract_primitive(
    binding: &MeshBinding,
    prim: &gltf::Primitive<'_>,
    buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data],
) -> Option<VrmMesh> {
    let reader = prim.reader(|buf| buffers.get(buf.index()).map(|d| d.0.as_slice()));
    let vertices = read_primitive_vertices(&reader)?;
    let indices: Vec<u32> = reader.read_indices().map_or_else(
        || (0..u32::try_from(vertices.len()).unwrap_or(0)).collect(),
        |r| r.into_u32().collect(),
    );
    let pbr = prim.material().pbr_metallic_roughness();
    let base_color = pbr.base_color_factor();
    let shade_color = [
        base_color[0] * 0.72,
        base_color[1] * 0.72,
        base_color[2] * 0.78,
        base_color[3],
    ];
    let base_texture = pbr
        .base_color_texture()
        .and_then(|info| images.get(info.texture().source().index()))
        .and_then(decode_image_to_rgba8);
    let morph_deltas = reader
        .read_morph_targets()
        .map(|target| {
            target
                .0
                .map_or_else(|| vec![[0.0, 0.0, 0.0]; vertices.len()], Iterator::collect)
        })
        .collect();
    Some(VrmMesh {
        mesh_index: binding.mesh,
        node_index: binding.node,
        skin_index: binding.skin,
        vertices,
        indices,
        base_color,
        shade_color,
        base_texture,
        morph_deltas,
    })
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{HumanoidBone, VrmVersion};

    use super::load_vrm_bytes;
    use crate::error::AdapterError;
    use crate::vrm::synth::build_synthetic_vrm_glb;

    #[test]
    fn loads_synthetic_vrm10_glb_with_skeleton_morphs_and_springs() -> Result<(), AdapterError> {
        let glb = build_synthetic_vrm_glb();
        let asset = load_vrm_bytes(&glb)?;
        assert_eq!(asset.metadata.version, VrmVersion::Vrm10);
        assert!(asset.humanoid_node_map.contains_key(&HumanoidBone::Head));
        assert!(asset.humanoid_node_map.contains_key(&HumanoidBone::Hips));
        assert_eq!(asset.meshes.len(), 1);
        assert_eq!(asset.meshes[0].morph_deltas.len(), 2);
        assert_eq!(asset.spring_chains.len(), 1);
        assert_eq!(asset.skins.len(), 1);
        Ok(())
    }
}
