//! Strict *Parse, Don't Validate* bounds verification for loaded VRM assets.

use vstrem_domain::VrmVersion;

use super::error::VrmError;
use super::types::{LoadedVrmAsset, MorphBind, VrmExpressionBinding, VrmMesh, VrmTexture};

/// Validates all GPU buffer indices, morph target lengths, texture byte sizes,
/// skeleton node references, and `expression_bindings` on a [`LoadedVrmAsset`].
///
/// # Errors
///
/// Returns [`VrmError::InvalidBounds`] if any index or buffer length is out of range.
pub fn validate_loaded_asset(asset: &LoadedVrmAsset) -> Result<(), VrmError> {
    let node_count = asset.nodes.len();
    for (&bone, &node_idx) in &asset.humanoid_node_map {
        let ctx = format!("humanoid bone {}", bone.label());
        check_node_index(node_idx, node_count, &ctx)?;
    }
    for (skin_idx, skin) in asset.skins.iter().enumerate() {
        for (joint_idx, joint) in skin.iter().enumerate() {
            let ctx = format!("skin {skin_idx} joint {joint_idx}");
            check_node_index(joint.node_index, node_count, &ctx)?;
        }
    }
    for chain in &asset.spring_chains {
        for &node_idx in &chain.joint_nodes {
            check_node_index(
                node_idx,
                node_count,
                &format!("spring chain `{}`", chain.name),
            )?;
        }
    }
    for mesh in &asset.meshes {
        validate_mesh(mesh)?;
    }
    for binding in &asset.expression_bindings {
        validate_expression_binding(asset, binding)?;
    }
    Ok(())
}

fn check_node_index(node_idx: usize, node_count: usize, context: &str) -> Result<(), VrmError> {
    if node_idx >= node_count {
        return Err(VrmError::InvalidBounds(format!(
            "{context} references node {node_idx} >= {node_count}"
        )));
    }
    Ok(())
}

fn validate_expression_binding(
    asset: &LoadedVrmAsset,
    binding: &VrmExpressionBinding,
) -> Result<(), VrmError> {
    for mb in &binding.morph_binds {
        validate_morph_bind(asset, &binding.name, *mb)?;
    }
    if asset.meshes.is_empty() {
        return Ok(());
    }
    for cb in &binding.material_color_binds {
        let finite = cb.target_value.iter().all(|v| v.is_finite());
        let valid_mat = asset
            .meshes
            .iter()
            .any(|m| m.material_index == Some(cb.material_index));
        if !finite || !valid_mat {
            return Err(VrmError::InvalidBounds(format!(
                "expression `{}` materialColorBind material {} out of bounds",
                binding.name, cb.material_index
            )));
        }
    }
    for tb in &binding.texture_transform_binds {
        let finite = tb.scale.iter().chain(&tb.offset).all(|v| v.is_finite());
        let valid_mat = asset
            .meshes
            .iter()
            .any(|m| m.material_index == Some(tb.material_index));
        if !finite || !valid_mat {
            return Err(VrmError::InvalidBounds(format!(
                "expression `{}` textureTransformBind material {} out of bounds",
                binding.name, tb.material_index
            )));
        }
    }
    Ok(())
}

fn validate_morph_bind(
    asset: &LoadedVrmAsset,
    expr_name: &str,
    mb: MorphBind,
) -> Result<(), VrmError> {
    if !mb.weight.is_finite() {
        return Err(VrmError::InvalidBounds(format!(
            "expression `{expr_name}` morphBind weight is non-finite"
        )));
    }
    if asset.metadata.version == VrmVersion::Vrm10 {
        check_node_index(
            mb.target_node_or_mesh,
            asset.nodes.len(),
            &format!("expression `{expr_name}` morphBind"),
        )?;
    }
    if asset.meshes.is_empty() {
        return Ok(());
    }
    let has_target_morph = asset.meshes.iter().any(|m| {
        let target_matches = match asset.metadata.version {
            VrmVersion::Vrm10 => m.node_index == Some(mb.target_node_or_mesh),
            VrmVersion::Vrm0x => m.mesh_index == mb.target_node_or_mesh,
        };
        target_matches && mb.morph_index < m.morph_deltas.len()
    });
    if !has_target_morph {
        return Err(VrmError::InvalidBounds(format!(
            "expression `{expr_name}` morphBind target {} morph_index {} out of bounds",
            mb.target_node_or_mesh, mb.morph_index
        )));
    }
    Ok(())
}

fn validate_mesh(mesh: &VrmMesh) -> Result<(), VrmError> {
    let vert_len = mesh.vertices.len();
    for (i, &idx) in mesh.indices.iter().enumerate() {
        if usize::try_from(idx).unwrap_or(usize::MAX) >= vert_len {
            return Err(VrmError::InvalidBounds(format!(
                "mesh {} index[{i}] = {idx} >= {vert_len}",
                mesh.mesh_index
            )));
        }
    }
    for (m_idx, deltas) in mesh.morph_deltas.iter().enumerate() {
        if deltas.len() != vert_len {
            return Err(VrmError::InvalidBounds(format!(
                "mesh {} morph[{m_idx}] len {} != {vert_len}",
                mesh.mesh_index,
                deltas.len()
            )));
        }
    }
    for (slot, tex) in [
        ("base", mesh.base_texture.as_ref()),
        ("shade", mesh.shade_texture.as_ref()),
        ("emissive", mesh.emissive_texture.as_ref()),
        ("matcap", mesh.matcap_texture.as_ref()),
    ] {
        if let Some(t) = tex {
            validate_texture(mesh.mesh_index, slot, t)?;
        }
    }
    Ok(())
}

fn validate_texture(mesh_index: usize, slot: &str, tex: &VrmTexture) -> Result<(), VrmError> {
    let expected = usize::try_from(tex.width)
        .ok()
        .and_then(|w| {
            usize::try_from(tex.height)
                .ok()
                .and_then(|h| w.checked_mul(h))
        })
        .and_then(|px| px.checked_mul(4));
    if expected != Some(tex.rgba.len()) {
        return Err(VrmError::InvalidBounds(format!(
            "mesh {mesh_index} {slot} texture {}x{}*4 != {} bytes",
            tex.width,
            tex.height,
            tex.rgba.len()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{check_node_index, validate_mesh};
    use crate::error::VrmError;
    use crate::types::{MToonMaterialParams, MaterialAlphaMode, UvTransform, VrmMesh, VrmTexture};

    #[test]
    fn rejects_invalid_node_and_texture_bounds() {
        assert!(matches!(
            check_node_index(3, 3, "test"),
            Err(VrmError::InvalidBounds(_))
        ));
        let mesh = VrmMesh {
            mesh_index: 0,
            node_index: None,
            skin_index: None,
            material_index: None,
            vertices: Vec::new(),
            indices: Vec::new(),
            base_color: [1.0; 4],
            shade_color: [1.0; 4],
            base_uv_transform: UvTransform::default(),
            alpha_mode: MaterialAlphaMode::Opaque,
            mtoon: MToonMaterialParams::default(),
            base_texture: Some(VrmTexture {
                width: 2,
                height: 2,
                rgba: vec![0; 12],
            }),
            shade_texture: None,
            emissive_texture: None,
            matcap_texture: None,
            morph_deltas: Vec::new(),
        };
        assert!(matches!(
            validate_mesh(&mesh),
            Err(VrmError::InvalidBounds(_))
        ));
    }
}
