//! Pure skeleton pose solver (VRM 0.x / 1.0 character-space A-pose) and skinning palette builder.

use glam::{EulerRot, Mat4, Quat, Vec3};
use vstrem_domain::{AppState, HumanoidBone, VrmVersion};

use super::apose::compute_apose_arm_deltas;
pub use super::camera_mat::compute_camera_matrices;
use crate::vrm::LoadedVrmAsset;

/// Maximum number of skinning bones uploaded to the GPU bone palette uniform.
pub const MAX_SKIN_BONES: usize = 256;

struct PoseCtx<'a> {
    asset: &'a LoadedVrmAsset,
    rest_world: &'a [Mat4],
    root_rot: Quat,
}

/// Computes the world-space transform of every node in `asset` after applying
/// `AppState` motion (root pose, head rotation, breathing, idle sway), A-pose, and `SpringBone`s.
#[must_use]
pub fn compute_posed_world_transforms(
    asset: &LoadedVrmAsset,
    state: &AppState,
    spring_rotations: &[(usize, Quat)],
) -> Vec<Mat4> {
    let root_fix = root_fix_matrix(asset.metadata.version);
    let rest_locals: Vec<Mat4> = asset
        .nodes
        .iter()
        .map(|n| Mat4::from_scale_rotation_translation(n.scale, n.rotation, n.translation))
        .collect();
    let rest_world = resolve_all_world_nodes(asset, root_fix, &rest_locals);
    let pctx = PoseCtx {
        asset,
        rest_world: &rest_world,
        root_rot: Quat::from_mat4(&root_fix).normalize(),
    };
    let mut local_pos: Vec<Vec3> = asset.nodes.iter().map(|n| n.translation).collect();
    let mut local_rot: Vec<Quat> = asset.nodes.iter().map(|n| n.rotation).collect();
    let local_scale: Vec<Vec3> = asset.nodes.iter().map(|n| n.scale).collect();

    apply_humanoid_motion(&pctx, state, &mut local_pos, &mut local_rot);
    for &(node_idx, delta_rot) in spring_rotations {
        apply_node_char_rot(&pctx, &mut local_rot, node_idx, delta_rot);
    }

    let locals: Vec<Mat4> = (0..asset.nodes.len())
        .map(|i| Mat4::from_scale_rotation_translation(local_scale[i], local_rot[i], local_pos[i]))
        .collect();
    resolve_all_world_nodes(asset, root_fix, &locals)
}

fn root_fix_matrix(version: VrmVersion) -> Mat4 {
    if version == VrmVersion::Vrm0x {
        Mat4::from_rotation_y(std::f32::consts::PI)
    } else {
        Mat4::IDENTITY
    }
}

fn resolve_all_world_nodes(asset: &LoadedVrmAsset, root_fix: Mat4, locals: &[Mat4]) -> Vec<Mat4> {
    let hctx = HierarchyCtx {
        asset,
        locals,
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
    ctx: &PoseCtx<'_>,
    state: &AppState,
    local_pos: &mut [Vec3],
    local_rot: &mut [Quat],
) {
    let motion = &state.motion;
    let breath = motion.breathing_phase_rad.sin() * motion.breathing_amplitude.get();
    let sway = motion.idle_phase_rad.sin() * 0.02;

    if let Some(&hips) = ctx.asset.humanoid_node_map.get(&HumanoidBone::Hips)
        && hips < local_pos.len()
    {
        local_pos[hips] += motion.root_position;
        apply_node_char_rot(ctx, local_rot, hips, motion.root_rotation);
    }
    let neck_rot = if motion.neck_rotation.dot(Quat::IDENTITY).abs() < 0.999_99 {
        motion.neck_rotation
    } else {
        Quat::IDENTITY.slerp(motion.head_rotation, 0.35)
    };
    for (bone, delta) in [
        (HumanoidBone::Spine, Quat::from_rotation_z(sway)),
        (HumanoidBone::Chest, Quat::from_rotation_x(breath * 0.06)),
        (
            HumanoidBone::LeftShoulder,
            Quat::from_rotation_z(breath * 0.03),
        ),
        (
            HumanoidBone::RightShoulder,
            Quat::from_rotation_z(-breath * 0.03),
        ),
        (HumanoidBone::Neck, neck_rot),
        (HumanoidBone::Head, motion.head_rotation),
        (HumanoidBone::LeftEye, motion.left_eye_rotation),
        (HumanoidBone::RightEye, motion.right_eye_rotation),
    ] {
        apply_bone_char_rot(ctx, local_rot, bone, delta);
    }
    if state.system.auto_normalize_tpose {
        for (bone, delta) in
            compute_apose_arm_deltas(ctx.asset, ctx.rest_world, &state.peripheral_rig.ik_targets)
        {
            apply_bone_char_rot(ctx, local_rot, bone, delta);
        }
    }
    apply_bone_offsets(ctx, state, local_rot);
}

fn apply_bone_offsets(ctx: &PoseCtx<'_>, state: &AppState, local_rot: &mut [Quat]) {
    for (&bone, offset) in &state.bone_offsets {
        if offset.euler_offset_rad.is_finite() {
            let delta = Quat::from_euler(
                EulerRot::XYZ,
                offset.euler_offset_rad.x,
                offset.euler_offset_rad.y,
                offset.euler_offset_rad.z,
            );
            apply_bone_char_rot(ctx, local_rot, bone, delta);
        }
    }
}

fn apply_bone_char_rot(
    ctx: &PoseCtx<'_>,
    local_rot: &mut [Quat],
    bone: HumanoidBone,
    char_delta: Quat,
) {
    if let Some(&idx) = ctx.asset.humanoid_node_map.get(&bone) {
        apply_node_char_rot(ctx, local_rot, idx, char_delta);
    }
}

fn apply_node_char_rot(ctx: &PoseCtx<'_>, local_rot: &mut [Quat], idx: usize, char_delta: Quat) {
    if idx >= local_rot.len() || !char_delta.is_finite() {
        return;
    }
    let parent_world_rot = ctx
        .asset
        .nodes
        .get(idx)
        .and_then(|n| n.parent)
        .and_then(|p| ctx.rest_world.get(p))
        .map_or(ctx.root_rot, |m| m.to_scale_rotation_translation().1)
        .normalize();
    let local_delta = parent_world_rot.inverse() * char_delta * parent_world_rot;
    local_rot[idx] = (local_delta * local_rot[idx]).normalize();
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

        let mut kb_state = AppState::default();
        kb_state.peripheral_rig.ik_targets.left_hand = glam::Vec3::new(-0.18, 0.0, 0.12);
        kb_state.peripheral_rig.ik_targets.right_hand = glam::Vec3::new(0.28, 0.0, 0.18);
        kb_state.peripheral_rig.ik_targets.left_finger_curl =
            vstrem_domain::UnitFloat::clamped(0.6);
        let kb_world = compute_posed_world_transforms(&asset, &kb_state, &[]);
        assert!(kb_world.iter().all(glam::Mat4::is_finite));
        Ok(())
    }
}
