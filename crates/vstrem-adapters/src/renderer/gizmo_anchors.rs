//! Pure humanoid bone & prop anchor world-space lookup (`gizmo_overlays` & `gizmo_scene` leaf).

use glam::{Mat4, Vec3};
use vstrem_domain::{AppState, HumanoidBone, PropSlot};

use super::gizmo_primitives::GizmoPalette;
use crate::vrm::LoadedVrmAsset;

/// Borrowed scene context for building 3D props and `StagedTarget` gizmo overlays.
pub struct GizmoSceneCtx<'a> {
    /// Active simulation state (`live` or `staged`).
    pub state: &'a AppState,
    /// Optional loaded VRM asset for humanoid bone & spring-chain world lookup.
    pub asset: Option<&'a LoadedVrmAsset>,
    /// Posed world transforms of all glTF nodes in `asset`.
    pub world: &'a [Mat4],
    /// Resolved CIELAB token gizmo palette.
    pub pal: &'a GizmoPalette,
}

const DEFAULT_BONE_POS: &[(HumanoidBone, Vec3)] = &[
    (HumanoidBone::Hips, Vec3::new(0.0, 0.95, 0.0)),
    (HumanoidBone::Spine, Vec3::new(0.0, 1.10, 0.0)),
    (HumanoidBone::Neck, Vec3::new(0.0, 1.40, 0.0)),
    (HumanoidBone::Head, Vec3::new(0.0, 1.50, 0.0)),
    (HumanoidBone::LeftUpperArm, Vec3::new(-0.22, 1.32, 0.0)),
    (HumanoidBone::RightUpperArm, Vec3::new(0.22, 1.32, 0.0)),
    (HumanoidBone::LeftLowerArm, Vec3::new(-0.36, 1.14, 0.0)),
    (HumanoidBone::RightLowerArm, Vec3::new(0.36, 1.14, 0.0)),
    (HumanoidBone::LeftHand, Vec3::new(-0.44, 0.98, 0.08)),
    (HumanoidBone::RightHand, Vec3::new(0.44, 0.98, 0.08)),
];

/// Resolves the world-space position of `bone` from `asset` and `world_transforms`.
#[must_use]
pub fn resolve_bone_world(
    bone: HumanoidBone,
    asset: Option<&LoadedVrmAsset>,
    world: &[Mat4],
) -> Vec3 {
    if let Some(a) = asset
        && let Some(&idx) = a.humanoid_node_map.get(&bone)
        && let Some(mat) = world.get(idx)
    {
        return mat.w_axis.truncate();
    }
    DEFAULT_BONE_POS
        .iter()
        .find(|(b, _)| *b == bone)
        .map_or(Vec3::new(0.0, 1.25, 0.0), |(_, p)| *p)
}

/// Resolves the world-space anchor position for a [`PropSlot`].
#[must_use]
pub fn resolve_prop_anchor_world(
    slot: PropSlot,
    asset: Option<&LoadedVrmAsset>,
    world: &[Mat4],
) -> Vec3 {
    match slot {
        PropSlot::Head => resolve_bone_world(HumanoidBone::Head, asset, world),
        PropSlot::LeftHand => resolve_bone_world(HumanoidBone::LeftHand, asset, world),
        PropSlot::RightHand => resolve_bone_world(HumanoidBone::RightHand, asset, world),
        PropSlot::Back => resolve_bone_world(HumanoidBone::Chest, asset, world),
        PropSlot::Desk => Vec3::new(0.0, 1.05, 0.35),
    }
}

/// Resolves the world-space center of the active prop (or default `RightHand` anchor if none).
#[must_use]
pub fn active_prop_world_center(
    state: &AppState,
    asset: Option<&LoadedVrmAsset>,
    world: &[Mat4],
) -> Vec3 {
    let props = &state.props.props;
    if let Some(prop) = props
        .values()
        .find(|p| p.visible)
        .or_else(|| props.values().next())
    {
        return resolve_prop_anchor_world(prop.slot, asset, world) + prop.local_offset;
    }
    resolve_prop_anchor_world(PropSlot::RightHand, asset, world)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppState, HumanoidBone, PropSlot};

    use super::{active_prop_world_center, resolve_bone_world, resolve_prop_anchor_world};

    #[test]
    fn resolves_default_bone_and_prop_anchors() {
        let head = resolve_bone_world(HumanoidBone::Head, None, &[]);
        assert!((head.y - 1.50).abs() < 1e-5);
        assert_eq!(resolve_prop_anchor_world(PropSlot::Head, None, &[]), head);
        let right = resolve_bone_world(HumanoidBone::RightHand, None, &[]);
        assert_eq!(
            active_prop_world_center(&AppState::default(), None, &[]),
            right
        );
    }
}
