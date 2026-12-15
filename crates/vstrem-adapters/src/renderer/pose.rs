//! Pure skeleton pose solver and orbit camera view-projection matrix builder.

use glam::{Mat4, Quat, Vec3, Vec4};
use vstrem_domain::{AppState, HumanoidBone, StageCameraState};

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
    for &(node_idx, rot) in spring_rotations {
        if let Some(slot) = local_rot.get_mut(node_idx)
            && rot.is_finite()
        {
            *slot = rot.normalize();
        }
    }

    let mut world = vec![Mat4::IDENTITY; asset.nodes.len()];
    for idx in 0..asset.nodes.len() {
        let local =
            Mat4::from_scale_rotation_translation(local_scale[idx], local_rot[idx], local_pos[idx]);
        world[idx] = match asset.nodes[idx].parent {
            Some(parent_idx) if parent_idx < idx => world[parent_idx] * local,
            _ => local,
        };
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
    apply_hand_ik(asset, state, local_pos);
}

fn apply_hand_ik(asset: &LoadedVrmAsset, state: &AppState, local_pos: &mut [Vec3]) {
    let ik = &state.peripheral_rig.ik_targets;
    if let Some(&lh) = asset.humanoid_node_map.get(&HumanoidBone::LeftHand)
        && lh < local_pos.len()
    {
        local_pos[lh] += ik.left_hand;
    }
    if let Some(&rh) = asset.humanoid_node_map.get(&HumanoidBone::RightHand)
        && rh < local_pos.len()
    {
        local_pos[rh] += ik.right_hand;
    }
}

fn apply_bone_rot(asset: &LoadedVrmAsset, local_rot: &mut [Quat], bone: HumanoidBone, delta: Quat) {
    if let Some(&idx) = asset.humanoid_node_map.get(&bone)
        && idx < local_rot.len()
        && delta.is_finite()
    {
        local_rot[idx] = (local_rot[idx] * delta).normalize();
    }
}

/// Computes the GPU skinning matrix palette (`world_transform * inverse_bind_matrix`).
#[must_use]
pub fn compute_skin_palette(asset: &LoadedVrmAsset, world_transforms: &[Mat4]) -> Vec<Mat4> {
    let mut palette = vec![Mat4::IDENTITY; MAX_SKIN_BONES];
    for (slot, joint) in asset.skin_joints.iter().take(MAX_SKIN_BONES).enumerate() {
        if let Some(&world) = world_transforms.get(joint.node_index) {
            let mat = world * joint.inverse_bind_matrix;
            if mat.is_finite() {
                palette[slot] = mat;
            }
        }
    }
    palette
}

/// Computes the camera `view_proj` matrix and world-space eye position from [`StageCameraState`].
#[must_use]
pub fn compute_camera_matrices(camera: &StageCameraState, viewport_aspect: f32) -> (Mat4, Vec3) {
    let aspect = if viewport_aspect.is_finite() && viewport_aspect > 0.05 {
        viewport_aspect
    } else {
        camera.aspect_ratio.ratio()
    };
    let dist = camera.distance.clamp(0.2, 20.0);
    let pitch = camera.pitch_rad.clamp(-1.45, 1.45);
    let yaw = camera.yaw_rad;

    let offset = Vec3::new(
        dist * pitch.cos() * yaw.sin(),
        dist * pitch.sin(),
        dist * pitch.cos() * yaw.cos(),
    );
    let eye = camera.target + offset;
    let view = look_at_rh(eye, camera.target, Vec3::Y);
    let proj = perspective_rh(camera.fov.get().to_radians(), aspect, 0.05, 50.0);
    (proj * view, eye)
}

fn look_at_rh(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    let f = (center - eye).normalize_or_zero();
    let s = f.cross(up).normalize_or_zero();
    let u = s.cross(f);
    Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    )
}

fn perspective_rh(fov_y_rad: f32, aspect: f32, z_near: f32, z_far: f32) -> Mat4 {
    let f = 1.0 / (fov_y_rad * 0.5).tan();
    let r = z_far / (z_near - z_far);
    Mat4::from_cols(
        Vec4::new(f / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, r, -1.0),
        Vec4::new(0.0, 0.0, r * z_near, 0.0),
    )
}

#[cfg(test)]
mod tests {
    use glam::Quat;
    use vstrem_domain::AppState;

    use super::{compute_camera_matrices, compute_posed_world_transforms, compute_skin_palette};
    use crate::error::AdapterError;
    use crate::vrm::{build_synthetic_vrm_glb, load_vrm_bytes};

    #[test]
    fn computes_finite_pose_palette_and_camera_matrices() -> Result<(), AdapterError> {
        let asset = load_vrm_bytes(&build_synthetic_vrm_glb())?;
        let mut state = AppState::default();
        state.motion.head_rotation = Quat::from_rotation_y(0.4);
        let world = compute_posed_world_transforms(&asset, &state, &[]);
        assert_eq!(world.len(), asset.nodes.len());
        assert!(world.iter().all(glam::Mat4::is_finite));

        let palette = compute_skin_palette(&asset, &world);
        assert_eq!(palette.len(), super::MAX_SKIN_BONES);
        assert!(palette.iter().all(glam::Mat4::is_finite));

        let (vp, eye) = compute_camera_matrices(&state.camera, 16.0 / 9.0);
        assert!(vp.is_finite());
        assert!(eye.is_finite());
        assert!(eye.z > 0.0);
        Ok(())
    }
}
