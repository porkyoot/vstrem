//! Adapter bridge constructing `vstrem_core::spring::SpringBoneSolver` from a [`LoadedVrmAsset`].

use glam::Vec3;
pub use vstrem_core::spring::{SpringBoneSolver, SpringJointDesc};

use crate::vrm::LoadedVrmAsset;

/// Extracts a pure [`SpringJointDesc`] topology from a [`LoadedVrmAsset`] and constructs
/// a deterministic [`SpringBoneSolver`].
#[must_use]
pub fn spring_solver_from_asset(asset: &LoadedVrmAsset) -> SpringBoneSolver {
    let mut topology = Vec::new();
    for (chain_idx, chain) in asset.spring_chains.iter().enumerate() {
        for pair in chain.joint_nodes.windows(2) {
            let parent_node = pair[0];
            let child_node = pair[1];
            let Some(child) = asset.nodes.get(child_node) else {
                continue;
            };
            let rest_vec = if child.translation.length_squared() > 1e-6 {
                child.translation
            } else {
                Vec3::new(0.0, -0.1, 0.0)
            };
            topology.push(SpringJointDesc {
                parent_node,
                rest_dir: rest_vec.normalize_or_zero(),
                bone_length: rest_vec.length().clamp(0.01, 2.0),
                stiffness: chain.stiffness,
                drag_force: chain.drag_force,
                gravity_power: chain.gravity_power,
                group_index: chain_idx,
            });
        }
    }
    SpringBoneSolver::from_topology(topology)
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use vstrem_domain::{AppState, UnitFloat};

    use super::spring_solver_from_asset;
    use crate::error::AdapterError;
    use crate::renderer::pose::compute_posed_world_transforms;
    use crate::vrm::{build_synthetic_vrm_glb, load_vrm_bytes};

    #[test]
    fn spring_bone_solver_reacts_to_wind_without_nans() -> Result<(), AdapterError> {
        let asset = load_vrm_bytes(&build_synthetic_vrm_glb())?;
        let mut solver = spring_solver_from_asset(&asset);
        assert_eq!(solver.joint_count(), 1);

        let mut state = AppState::default();
        state.wind.enabled = true;
        state.wind.current_wind_force = Vec3::new(3.0, 0.0, 1.0);
        state.wind.gravity_scale = UnitFloat::ONE;

        let world = compute_posed_world_transforms(&asset, &state, &[]);
        let overrides = solver.step(&world, &state.wind, 0.016);
        assert_eq!(overrides.len(), 1);
        assert!(overrides[0].1.is_finite());
        Ok(())
    }
}
