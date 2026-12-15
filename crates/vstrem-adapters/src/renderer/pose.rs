//! Pure skeleton pose solver and skinning palette builder.

use glam::{Mat4, Quat, Vec3};
use vstrem_domain::{AppState, HumanoidBone, VrmVersion};

pub use super::camera_mat::compute_camera_matrices;
use crate::vrm::LoadedVrmAsset;

/// Maximum number of skinning bones uploaded to the GPU bone palette uniform.
pub const MAX_SKIN_BONES: usize = 128;

/// Computes the world-space transform of every node in `asset` after applying
/// `AppState` motion (root pose, head rotation, breathing, idle sway) and hand IK offsets.
#[must_use]
pub fn compute_posed_world_transforms(
    asset: &LoadedVrmAsset,
    state: &AppState,
    spring_rotations: &[(usize, Quat)],
) -> Vec<Mat4> {
    let mut local_pos: Vec<Vec3> = asset.nodes.iter().map(|n| n.translation).collect();
    let mut local_rot: Vec<Quat> = asset.nodes.iter().map(|n| n.rotation).collect();
    let local_scale: Vec<Vec3> = asset.nodes.iter().map(|n| n.scale).collect();

    apply_humanoid_motion(asset, state, &mut local_pos, &mut local_rot);
    for &(node_idx, delta_rot) in spring_rotations {
        if let Some(slot) = local_rot.get_mut(node_idx)
            && delta_rot.is_finite()
        {
            *slot = (delta_rot * *slot).normalize();
        }
    }

    let locals: Vec<Mat4> = (0..asset.nodes.len())
        .map(|i| Mat4::from_scale_rotation_translation(local_scale[i], local_rot[i], local_pos[i]))
        .collect();
    let root_fix = if asset.metadata.version == VrmVersion::Vrm0x {
        Mat4::from_rotation_y(std::f32::consts::PI)
    } else {
        Mat4::IDENTITY
    };
    let hctx = HierarchyCtx {
        asset,
        locals: &locals,
        root_fix,
    };
    let mut cache: Vec<Option<Mat4>> = vec![None; asset.nodes.len()];
    for idx in 0..asset.nodes.len() {
        resolve_world_node(&hctx, &mut cache, idx);
    }
    cache.into_iter().map(|m| m.unwrap_or(root_fix)).collect()
}

struct HierarchyCtx<'a> {
    asset: &'a LoadedVrmAsset,
    locals: &'a [Mat4],
    root_fix: Mat4,
}

fn resolve_world_node(ctx: &HierarchyCtx<'_>, cache: &mut [Option<Mat4>], idx: usize) -> Mat4 {
    if let Some(mat) = cache.get(idx).and_then(|&v| v) {
        return mat;
    }
    if let Some(slot) = cache.get_mut(idx) {
        *slot = Some(ctx.root_fix);
    }
    let local = ctx.locals.get(idx).copied().unwrap_or(Mat4::IDENTITY);
    let world = match ctx.asset.nodes.get(idx).and_then(|n| n.parent) {
        Some(parent_idx) if parent_idx != idx => resolve_world_node(ctx, cache, parent_idx) * local,
        _ => ctx.root_fix * local,
    };
    if let Some(slot) = cache.get_mut(idx) {
        *slot = Some(world);
    }
    world
}

fn apply_humanoid_motion(
    asset: &LoadedVrmAsset,
    state: &AppState,
    local_pos: &mut [Vec3],
    local_rot: &mut [Quat],
) {
    let motion = &state.motion;
    let breath = motion.breathing_phase_rad.sin() * motion.breathing_amplitude.get();
    let sway = motion.idle_phase_rad.sin() * 0.02;

    if let Some(&hips) = asset.humanoid_node_map.get(&HumanoidBone::Hips)
        && hips < local_pos.len()
    {
        local_pos[hips] += motion.root_position;
        local_rot[hips] = (local_rot[hips] * motion.root_rotation).normalize();
    }
    apply_bone_rot(
        asset,
        local_rot,
        HumanoidBone::Spine,
        Quat::from_rotation_z(sway),
    );
    apply_bone_rot(
        asset,
        local_rot,
        HumanoidBone::Chest,
        Quat::from_rotation_x(breath * 0.06),
    );
    apply_bone_rot(
        asset,
        local_rot,
        HumanoidBone::Neck,
        Quat::IDENTITY.slerp(motion.head_rotation, 0.35),
    );
    apply_bone_rot(
        asset,
        local_rot,
        HumanoidBone::Head,
        Quat::IDENTITY.slerp(motion.head_rotation, 0.65),
    );
    apply_relaxed_arm_pose(asset, state, local_rot);
}

fn apply_relaxed_arm_pose(asset: &LoadedVrmAsset, state: &AppState, local_rot: &mut [Quat]) {
    let ik = &state.peripheral_rig.ik_targets;
    // Relax arms down from bind T-pose into a natural A-pose, modulated by peripheral IK.
    let left_drop = ik.left_hand.y.mul_add(0.8, -1.12).clamp(-1.35, 0.4);
    let right_drop = ik.right_hand.y.mul_add(-0.8, 1.12).clamp(-0.4, 1.35);
    apply_bone_rot(
        asset,
        local_rot,
        HumanoidBone::LeftUpperArm,
        Quat::from_rotation_z(left_drop),
    );
    apply_bone_rot(
        asset,
        local_rot,
        HumanoidBone::RightUpperArm,
        Quat::from_rotation_z(right_drop),
    );
    apply_bone_rot(
        asset,
        local_rot,
        HumanoidBone::LeftLowerArm,
        Quat::from_rotation_y(ik.left_hand.z.mul_add(0.4, 0.18)),
    );
    apply_bone_rot(
        asset,
        local_rot,
        HumanoidBone::RightLowerArm,
        Quat::from_rotation_y(ik.right_hand.z.mul_add(-0.4, -0.18)),
    );
}

fn apply_bone_rot(asset: &LoadedVrmAsset, local_rot: &mut [Quat], bone: HumanoidBone, delta: Quat) {
    if let Some(&idx) = asset.humanoid_node_map.get(&bone)
        && idx < local_rot.len()
        && delta.is_finite()
    {
        local_rot[idx] = (local_rot[idx] * delta).normalize();
    }
}

/// Computes the GPU skinning matrix palette for a specific glTF skin index
/// (`world_transform * inverse_bind_matrix`).
#[must_use]
pub fn compute_skin_palette(
    asset: &LoadedVrmAsset,
    skin_index: Option<usize>,
    world_transforms: &[Mat4],
) -> Vec<Mat4> {
    let mut palette = vec![Mat4::IDENTITY; MAX_SKIN_BONES];
    let Some(joints) = skin_index.and_then(|idx| asset.skins.get(idx)) else {
        return palette;
    };
    for (slot, joint) in joints.iter().take(MAX_SKIN_BONES).enumerate() {
        if let Some(&world) = world_transforms.get(joint.node_index) {
            let mat = world * joint.inverse_bind_matrix;
            if mat.is_finite() {
                palette[slot] = mat;
            }
        }
    }
    palette
}

#[cfg(test)]
mod tests {
    use glam::Quat;
    use vstrem_domain::AppState;

    use super::{compute_posed_world_transforms, compute_skin_palette};
    use crate::error::AdapterError;
    use crate::vrm::{build_synthetic_vrm_glb, load_vrm_bytes};

    #[test]
    fn computes_finite_pose_and_skin_palette() -> Result<(), AdapterError> {
        let asset = load_vrm_bytes(&build_synthetic_vrm_glb())?;
        let mut state = AppState::default();
        state.motion.head_rotation = Quat::from_rotation_y(0.4);
        let world = compute_posed_world_transforms(&asset, &state, &[]);
        assert_eq!(world.len(), asset.nodes.len());
        assert!(world.iter().all(glam::Mat4::is_finite));

        let palette = compute_skin_palette(&asset, Some(0), &world);
        assert_eq!(palette.len(), super::MAX_SKIN_BONES);
        assert!(palette.iter().all(glam::Mat4::is_finite));
        Ok(())
    }
}
