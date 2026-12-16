//! Pure rest-pose-aware A-pose solver for VRM 0.x and VRM 1.0 humanoid arms.

use glam::{Mat4, Quat, Vec3};
use vstrem_domain::{HandIkTargets, HumanoidBone};

use crate::vrm::LoadedVrmAsset;

/// Target A-pose arm angle below horizontal (`~47 deg`) for a relaxed stance clear of chubby torsos.
const TARGET_APOSE_DROP_RAD: f32 = 0.82;

/// Computes character-space delta rotations for `(LeftUpperArm, RightUpperArm, LeftLowerArm, RightLowerArm)`
/// that bring any VRM 0.x / 1.0 T-pose (or partial A-pose) into a natural ~38° A-pose without torso clipping.
#[must_use]
pub fn compute_apose_arm_deltas(
    asset: &LoadedVrmAsset,
    rest_world: &[Mat4],
    ik: &HandIkTargets,
) -> [(HumanoidBone, Quat); 4] {
    let l_cur = rest_arm_drop_rad(
        asset,
        rest_world,
        HumanoidBone::LeftUpperArm,
        HumanoidBone::LeftLowerArm,
    );
    let r_cur = rest_arm_drop_rad(
        asset,
        rest_world,
        HumanoidBone::RightUpperArm,
        HumanoidBone::RightLowerArm,
    );
    let l_delta = (ik
        .left_hand
        .y
        .mul_add(-0.6, TARGET_APOSE_DROP_RAD)
        .clamp(0.15, 0.95)
        - l_cur)
        .clamp(-0.9, 0.9);
    let r_delta = (ik
        .right_hand
        .y
        .mul_add(-0.6, TARGET_APOSE_DROP_RAD)
        .clamp(0.15, 0.95)
        - r_cur)
        .clamp(-0.9, 0.9);
    let l_elbow = ik.left_hand.z.mul_add(0.35, 0.10).clamp(-0.2, 1.2);
    let r_elbow = ik.right_hand.z.mul_add(0.35, 0.10).clamp(-0.2, 1.2);

    [
        (HumanoidBone::LeftUpperArm, Quat::from_rotation_z(-l_delta)),
        (HumanoidBone::RightUpperArm, Quat::from_rotation_z(r_delta)),
        (HumanoidBone::LeftLowerArm, Quat::from_rotation_y(-l_elbow)),
        (HumanoidBone::RightLowerArm, Quat::from_rotation_y(r_elbow)),
    ]
}

fn rest_arm_drop_rad(
    asset: &LoadedVrmAsset,
    rest_world: &[Mat4],
    upper: HumanoidBone,
    lower: HumanoidBone,
) -> f32 {
    let Some(&u_idx) = asset.humanoid_node_map.get(&upper) else {
        return 0.0;
    };
    let Some(&l_idx) = asset.humanoid_node_map.get(&lower) else {
        return 0.0;
    };
    let (Some(&u_mat), Some(&l_mat)) = (rest_world.get(u_idx), rest_world.get(l_idx)) else {
        return 0.0;
    };
    let dir = (l_mat.transform_point3(Vec3::ZERO) - u_mat.transform_point3(Vec3::ZERO))
        .normalize_or_zero();
    if dir.length_squared() < 1e-4 {
        return 0.0;
    }
    (-dir.y).atan2(dir.x.hypot(dir.z).max(1e-4))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use glam::{Mat4, Quat, Vec3};
    use vstrem_domain::{HandIkTargets, HumanoidBone, VrmMetadata, VrmVersion};

    use super::{TARGET_APOSE_DROP_RAD, compute_apose_arm_deltas};
    use crate::vrm::{LoadedVrmAsset, VrmNode};

    #[test]
    fn tpose_drops_arms_downward_and_apose_does_not_overdrop() {
        let mut bones = BTreeMap::new();
        bones.insert(HumanoidBone::LeftUpperArm, 0);
        bones.insert(HumanoidBone::LeftLowerArm, 1);
        let asset = LoadedVrmAsset {
            metadata: VrmMetadata::new("Test", VrmVersion::Vrm10),
            nodes: vec![
                VrmNode {
                    name: "LUA".to_owned(),
                    parent: None,
                    translation: Vec3::new(0.2, 1.2, 0.0),
                    rotation: Quat::IDENTITY,
                    scale: Vec3::ONE,
                },
                VrmNode {
                    name: "LLA".to_owned(),
                    parent: Some(0),
                    translation: Vec3::new(0.3, 0.0, 0.0),
                    rotation: Quat::IDENTITY,
                    scale: Vec3::ONE,
                },
            ],
            humanoid_node_map: bones,
            skins: Vec::new(),
            meshes: Vec::new(),
            expression_bindings: Vec::new(),
            spring_chains: Vec::new(),
        };
        let rest_t = [
            Mat4::from_translation(Vec3::new(0.2, 1.2, 0.0)),
            Mat4::from_translation(Vec3::new(0.5, 1.2, 0.0)),
        ];
        let deltas = compute_apose_arm_deltas(&asset, &rest_t, &HandIkTargets::default());
        let dropped = deltas[0].1 * Vec3::X;
        assert!(dropped.y < -0.5);
        assert!(dropped.x > 0.5);

        let apose_y = -0.3 * TARGET_APOSE_DROP_RAD.sin();
        let apose_x = 0.3 * TARGET_APOSE_DROP_RAD.cos();
        let rest_a = [
            Mat4::from_translation(Vec3::new(0.2, 1.2, 0.0)),
            Mat4::from_translation(Vec3::new(0.2 + apose_x, 1.2 + apose_y, 0.0)),
        ];
        let deltas_a = compute_apose_arm_deltas(&asset, &rest_a, &HandIkTargets::default());
        assert!(deltas_a[0].1.angle_between(Quat::IDENTITY) < 1e-3);
    }
}
