//! Pure real-time Verlet `SpringBone` solver driven by `vstrem-core` wind and gravity.

use glam::{Mat4, Quat, Vec3};
use vstrem_domain::WindPhysicsState;

use crate::vrm::LoadedVrmAsset;

/// Runtime state for a single `SpringBone` tail joint.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SpringJointRuntime {
    parent_node: usize,
    rest_dir: Vec3,
    bone_length: f32,
    current_tail: Vec3,
    prev_tail: Vec3,
    initialized: bool,
    stiffness: f32,
    drag_force: f32,
    gravity_power: f32,
}

/// Deterministic Verlet solver for all `SpringBone` chains on a loaded VRM avatar.
#[derive(Debug, Clone, Default)]
pub struct SpringBoneSolver {
    joints: Vec<SpringJointRuntime>,
}

impl SpringBoneSolver {
    /// Initializes `SpringBone` runtime states from a [`LoadedVrmAsset`].
    #[must_use]
    pub fn from_asset(asset: &LoadedVrmAsset) -> Self {
        let mut joints = Vec::new();
        for chain in &asset.spring_chains {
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
                let bone_length = rest_vec.length().clamp(0.01, 2.0);
                let rest_dir = rest_vec.normalize_or_zero();
                joints.push(SpringJointRuntime {
                    parent_node,
                    rest_dir,
                    bone_length,
                    current_tail: Vec3::ZERO,
                    prev_tail: Vec3::ZERO,
                    initialized: false,
                    stiffness: chain.stiffness.get(),
                    drag_force: chain.drag_force.get(),
                    gravity_power: chain.gravity_power.get(),
                });
            }
        }
        Self { joints }
    }

    /// Returns the number of active spring joint pairs.
    #[must_use]
    pub const fn joint_count(&self) -> usize {
        self.joints.len()
    }

    /// Advances all `SpringBone` chains by `dt_s` seconds under `wind` and gravity,
    /// returning `(node_index, local_rotation)` overrides for the skeleton solver.
    pub fn step(
        &mut self,
        world_transforms: &[Mat4],
        wind: &WindPhysicsState,
        dt_s: f32,
    ) -> Vec<(usize, Quat)> {
        let dt = if dt_s.is_finite() {
            dt_s.clamp(0.0, 0.05)
        } else {
            0.0
        };
        let wind_force = if wind.current_wind_force.is_finite() {
            wind.current_wind_force
        } else {
            Vec3::ZERO
        };
        let gravity = Vec3::new(0.0, -9.81 * wind.gravity_scale.get(), 0.0);
        let env = StepEnv {
            dt,
            wind_force,
            gravity,
            damping_scale: wind.spring_damping.get(),
            stiffness_scale: wind.spring_stiffness_scale.get(),
        };

        let mut overrides = Vec::with_capacity(self.joints.len());
        for joint in &mut self.joints {
            if let Some(&parent_world) = world_transforms.get(joint.parent_node)
                && let Some(rot) = step_single_joint(joint, parent_world, env)
            {
                overrides.push((joint.parent_node, rot));
            }
        }
        overrides
    }
}

#[derive(Clone, Copy)]
struct StepEnv {
    dt: f32,
    wind_force: Vec3,
    gravity: Vec3,
    damping_scale: f32,
    stiffness_scale: f32,
}

fn step_single_joint(
    joint: &mut SpringJointRuntime,
    parent_world: Mat4,
    env: StepEnv,
) -> Option<Quat> {
    let head_pos = parent_world.transform_point3(Vec3::ZERO);
    let rest_world_dir = parent_world
        .transform_vector3(joint.rest_dir)
        .normalize_or_zero();
    if !joint.initialized {
        let init_tail = head_pos + rest_world_dir * joint.bone_length;
        joint.current_tail = init_tail;
        joint.prev_tail = init_tail;
        joint.initialized = true;
    }
    let damping = (1.0 - (joint.drag_force * env.damping_scale).clamp(0.0, 0.95)).clamp(0.05, 1.0);
    let velocity = (joint.current_tail - joint.prev_tail) * damping;
    let stiffness_force = rest_world_dir * (joint.stiffness * env.stiffness_scale * 12.0);
    let external = env.gravity * joint.gravity_power + env.wind_force * 2.5 + stiffness_force;

    let next_raw = joint.current_tail + velocity + external * (env.dt * env.dt);
    let delta = (next_raw - head_pos).normalize_or_zero();
    let dir = if delta.length_squared() > 1e-6 {
        delta
    } else {
        rest_world_dir
    };
    let next_tail = head_pos + dir * joint.bone_length;
    if next_tail.is_finite() {
        joint.prev_tail = joint.current_tail;
        joint.current_tail = next_tail;
    }
    let rot = Quat::from_rotation_arc(rest_world_dir, dir);
    rot.is_finite().then(|| rot.normalize())
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use vstrem_domain::{AppState, UnitFloat};

    use super::SpringBoneSolver;
    use crate::error::AdapterError;
    use crate::renderer::pose::compute_posed_world_transforms;
    use crate::vrm::{build_synthetic_vrm_glb, load_vrm_bytes};

    #[test]
    fn spring_bone_solver_reacts_to_wind_without_nans() -> Result<(), AdapterError> {
        let asset = load_vrm_bytes(&build_synthetic_vrm_glb())?;
        let mut solver = SpringBoneSolver::from_asset(&asset);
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
