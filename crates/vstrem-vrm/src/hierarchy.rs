//! Pure glTF scene-graph rest/posed world transform solver shared by `bounds` and `vstrem-adapters`.

use glam::Mat4;
use vstrem_domain::VrmVersion;

use super::types::LoadedVrmAsset;

struct RestHierarchy<'a> {
    asset: &'a LoadedVrmAsset,
    locals: &'a [Mat4],
    root_fix: Mat4,
}

/// Returns the VRM root orientation matrix (`PI` Y-rotation for legacy VRM 0.x, identity for VRM 1.0).
#[must_use]
pub fn vrm_root_fix_matrix(version: VrmVersion) -> Mat4 {
    if version == VrmVersion::Vrm0x {
        Mat4::from_rotation_y(core::f32::consts::PI)
    } else {
        Mat4::IDENTITY
    }
}

fn resolve_world_node(ctx: &RestHierarchy<'_>, cache: &mut [Option<Mat4>], idx: usize) -> Mat4 {
    if let Some(mat) = cache.get(idx).and_then(|&m| m) {
        return mat;
    }
    if let Some(slot) = cache.get_mut(idx) {
        *slot = Some(ctx.root_fix);
    }
    let local = ctx.locals.get(idx).copied().unwrap_or(Mat4::IDENTITY);
    let world = match ctx.asset.nodes.get(idx).and_then(|n| n.parent) {
        Some(parent) if parent != idx => resolve_world_node(ctx, cache, parent) * local,
        _ => ctx.root_fix * local,
    };
    if let Some(slot) = cache.get_mut(idx) {
        *slot = Some(world);
    }
    world
}

/// Resolves world-space matrices for all glTF nodes in `asset` given per-node `locals` and `root_fix`.
#[must_use]
pub fn resolve_all_world_nodes(
    asset: &LoadedVrmAsset,
    root_fix: Mat4,
    locals: &[Mat4],
) -> Vec<Mat4> {
    let ctx = RestHierarchy {
        asset,
        locals,
        root_fix,
    };
    let mut cache = vec![None; asset.nodes.len()];
    for idx in 0..asset.nodes.len() {
        resolve_world_node(&ctx, &mut cache, idx);
    }
    cache.into_iter().map(|m| m.unwrap_or(root_fix)).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use glam::{Mat4, Quat, Vec3};
    use vstrem_domain::{VrmMetadata, VrmVersion};

    use super::{resolve_all_world_nodes, vrm_root_fix_matrix};
    use crate::types::{LoadedVrmAsset, VrmNode};

    #[test]
    fn resolves_parent_child_transforms_and_vrm0x_root_rotation() {
        let nodes = vec![
            VrmNode {
                name: "Root".to_owned(),
                parent: None,
                translation: Vec3::new(0.0, 1.0, 0.2),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
            VrmNode {
                name: "Child".to_owned(),
                parent: Some(0),
                translation: Vec3::new(0.0, 0.5, 0.1),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
        ];
        let locals: Vec<Mat4> = nodes
            .iter()
            .map(|n| Mat4::from_scale_rotation_translation(n.scale, n.rotation, n.translation))
            .collect();
        let asset = LoadedVrmAsset {
            metadata: VrmMetadata::new("Test", VrmVersion::Vrm0x),
            nodes,
            humanoid_node_map: BTreeMap::new(),
            skins: Vec::new(),
            meshes: Vec::new(),
            expression_bindings: Vec::new(),
            spring_chains: Vec::new(),
        };
        let world =
            resolve_all_world_nodes(&asset, vrm_root_fix_matrix(VrmVersion::Vrm0x), &locals);
        assert!((world[1].w_axis.y - 1.5).abs() < 1e-5);
        assert!((world[1].w_axis.z + 0.3).abs() < 1e-5);
    }
}
