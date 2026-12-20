//! Pure bind-pose world-space hierarchy, bounding box, and humanoid landmark extraction (`AvatarBounds`).

use glam::{Mat4, Vec3};
use vstrem_domain::{AvatarBounds, HumanoidBone};

pub use super::hierarchy::{resolve_all_world_nodes, vrm_root_fix_matrix};
use super::types::{LoadedVrmAsset, VrmMesh, VrmSkinJoint, VrmVertex};

fn compute_rest_world_matrices(asset: &LoadedVrmAsset, root_fix: Mat4) -> Vec<Mat4> {
    let locals: Vec<Mat4> = asset
        .nodes
        .iter()
        .map(|n| Mat4::from_scale_rotation_translation(n.scale, n.rotation, n.translation))
        .collect();
    resolve_all_world_nodes(asset, root_fix, &locals)
}

fn build_skin_matrix_sets(skins: &[Vec<VrmSkinJoint>], rest_world: &[Mat4]) -> Vec<Vec<Mat4>> {
    skins
        .iter()
        .map(|joints| {
            joints
                .iter()
                .map(|j| {
                    rest_world
                        .get(j.node_index)
                        .copied()
                        .unwrap_or(Mat4::IDENTITY)
                        * j.inverse_bind_matrix
                })
                .collect()
        })
        .collect()
}

fn transform_vertex_bind_pose(v: &VrmVertex, skin_mats: Option<&[Mat4]>, node_mat: Mat4) -> Vec3 {
    let pos = Vec3::from_array(v.position);
    if let Some(mats) = skin_mats {
        let mut acc = Vec3::ZERO;
        let mut w_sum = 0.0_f32;
        for slot in 0..4 {
            let w = v.weights[slot];
            if w > 1e-6
                && let Ok(j_idx) = usize::try_from(v.joints[slot])
                && let Some(mat) = mats.get(j_idx)
            {
                acc += mat.transform_point3(pos) * w;
                w_sum += w;
            }
        }
        if w_sum > 1e-5 {
            return acc / w_sum;
        }
    }
    node_mat.transform_point3(pos)
}

fn accumulate_mesh_aabb(
    mesh: &VrmMesh,
    rest_world: &[Mat4],
    skin_sets: &[Vec<Mat4>],
    root_fix: Mat4,
) -> Option<(Vec3, Vec3)> {
    let skin_mats = mesh
        .skin_index
        .and_then(|s| skin_sets.get(s))
        .map(Vec::as_slice);
    let node_mat = mesh
        .node_index
        .and_then(|n| rest_world.get(n).copied())
        .unwrap_or(root_fix);
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    let mut any = false;
    for v in &mesh.vertices {
        let p = transform_vertex_bind_pose(v, skin_mats, node_mat);
        if p.is_finite() {
            min = min.min(p);
            max = max.max(p);
            any = true;
        }
    }
    any.then_some((min, max))
}

fn bone_fallback_aabb(asset: &LoadedVrmAsset, rest_world: &[Mat4]) -> Option<(Vec3, Vec3)> {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    let mut any = false;
    for &idx in asset.humanoid_node_map.values() {
        if let Some(mat) = rest_world.get(idx) {
            let p = mat.w_axis.truncate();
            if p.is_finite() {
                min = min.min(p);
                max = max.max(p);
                any = true;
            }
        }
    }
    any.then_some((min, max))
}

fn mesh_or_bone_aabb(
    asset: &LoadedVrmAsset,
    rest_world: &[Mat4],
    root_fix: Mat4,
) -> Option<(Vec3, Vec3)> {
    let skin_sets = build_skin_matrix_sets(&asset.skins, rest_world);
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    let mut any = false;
    for mesh in &asset.meshes {
        if let Some((m_min, m_max)) = accumulate_mesh_aabb(mesh, rest_world, &skin_sets, root_fix) {
            min = min.min(m_min);
            max = max.max(m_max);
            any = true;
        }
    }
    if any {
        Some((min, max))
    } else {
        bone_fallback_aabb(asset, rest_world)
    }
}

fn bone_rest_y(asset: &LoadedVrmAsset, rest_world: &[Mat4], bone: HumanoidBone) -> Option<f32> {
    let idx = *asset.humanoid_node_map.get(&bone)?;
    let y = rest_world.get(idx)?.w_axis.y;
    y.is_finite().then_some(y)
}

fn resolve_head_focus_y(asset: &LoadedVrmAsset, rest_world: &[Mat4], fallback_y: f32) -> f32 {
    let eye_y = match (
        bone_rest_y(asset, rest_world, HumanoidBone::LeftEye),
        bone_rest_y(asset, rest_world, HumanoidBone::RightEye),
    ) {
        (Some(l), Some(r)) => Some(f32::midpoint(l, r)),
        (l, r) => l.or(r),
    };
    eye_y
        .or_else(|| bone_rest_y(asset, rest_world, HumanoidBone::Head))
        .unwrap_or(fallback_y)
}

/// Computes the exact bind-pose world-space [`AvatarBounds`] of `asset` across all skinned/unskinned meshes
/// and humanoid bone rest transforms.
#[must_use]
pub fn compute_bind_pose_bounds(asset: &LoadedVrmAsset) -> Option<AvatarBounds> {
    let root_fix = vrm_root_fix_matrix(asset.metadata.version);
    let rest_world = compute_rest_world_matrices(asset, root_fix);
    let (min, max) = mesh_or_bone_aabb(asset, &rest_world, root_fix)?;
    let span_y = (max.y - min.y).max(0.0);
    let hips_y = bone_rest_y(asset, &rest_world, HumanoidBone::Hips)
        .unwrap_or_else(|| span_y.mul_add(0.52, min.y));
    let head_y = resolve_head_focus_y(asset, &rest_world, span_y.mul_add(0.84, min.y));
    AvatarBounds::sanitized(min, max, head_y, hips_y)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use glam::{Quat, Vec3};
    use vstrem_domain::{HumanoidBone, VrmMetadata, VrmVersion};

    use super::compute_bind_pose_bounds;
    use crate::types::{LoadedVrmAsset, VrmNode};

    #[test]
    fn computes_finite_bounds_from_humanoid_bone_hierarchy() {
        let nodes = vec![
            VrmNode {
                name: "LeftFoot".to_owned(),
                parent: None,
                translation: Vec3::new(-0.12, 0.0, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
            VrmNode {
                name: "Hips".to_owned(),
                parent: None,
                translation: Vec3::new(0.0, 0.88, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
            VrmNode {
                name: "Head".to_owned(),
                parent: Some(1),
                translation: Vec3::new(0.12, 0.62, 0.10),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
        ];
        let mut humanoid_node_map = BTreeMap::new();
        humanoid_node_map.insert(HumanoidBone::LeftFoot, 0);
        humanoid_node_map.insert(HumanoidBone::Hips, 1);
        humanoid_node_map.insert(HumanoidBone::Head, 2);
        let asset = LoadedVrmAsset {
            metadata: VrmMetadata::new("BoneTest", VrmVersion::Vrm10),
            nodes,
            humanoid_node_map,
            skins: Vec::new(),
            meshes: Vec::new(),
            expression_bindings: Vec::new(),
            spring_chains: Vec::new(),
        };
        let bounds = compute_bind_pose_bounds(&asset);
        assert!(bounds.is_some_and(|b| (b.height() - 1.50).abs() < 1e-4 && (b.head_y - 1.50).abs() < 1e-4));
    }
}
