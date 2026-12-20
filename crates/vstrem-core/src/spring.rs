//! Deterministic fixed-substep Verlet `SpringBone` solver driven by wind and gravity.

use glam::{Mat4, Quat, Vec3};
pub use vstrem_domain::Spring1D;
use vstrem_domain::{UnitFloat, WindPhysicsState};

const FIXED_SUBSTEP_S: f32 = 1.0 / 120.0;
const MAX_ACCUMULATED_S: f32 = 0.05;

/// Pure joint-pair topology descriptor extracted from a loaded VRM `SpringBone` chain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringJointDesc {
    /// Index of the parent node in the skeleton's node array.
    pub parent_node: usize,
    /// Rest direction vector from `parent_node` to its child node.
    pub rest_dir: Vec3,
    /// Bone segment length in meters.
    pub bone_length: f32,
    /// Restoring stiffness normalized to `[0.0, 1.0]`.
    pub stiffness: UnitFloat,
    /// Air drag / damping normalized to `[0.0, 1.0]`.
    pub drag_force: UnitFloat,
    /// Gravity influence normalized to `[0.0, 1.0]`.
    pub gravity_power: UnitFloat,
}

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

/// Deterministic Verlet solver for `SpringBone` chains using fixed `1/120` s substeps.
#[derive(Debug, Clone, Default)]
pub struct SpringBoneSolver {
    joints: Vec<SpringJointRuntime>,
    accumulator_s: f32,
}

impl SpringBoneSolver {
    /// Builds a [`SpringBoneSolver`] from a pure [`SpringJointDesc`] topology sequence.
    #[must_use]
    pub fn from_topology(topology: impl IntoIterator<Item = SpringJointDesc>) -> Self {
        let joints = topology
            .into_iter()
            .map(|desc| SpringJointRuntime {
                parent_node: desc.parent_node,
                rest_dir: desc.rest_dir.normalize_or_zero(),
                bone_length: desc.bone_length.clamp(0.01, 2.0),
                current_tail: Vec3::ZERO,
                prev_tail: Vec3::ZERO,
                initialized: false,
                stiffness: desc.stiffness.get(),
                drag_force: desc.drag_force.get(),
                gravity_power: desc.gravity_power.get(),
            })
            .collect();
        Self {
            joints,
            accumulator_s: 0.0,
        }
    }

    /// Returns the number of active spring joint pairs.
    #[must_use]
    pub const fn joint_count(&self) -> usize {
        self.joints.len()
    }

    /// Advances all `SpringBone` chains using fixed `1/120` s substeps with a bounded accumulator,
    /// returning `(node_index, local_rotation)` overrides for the skeleton solver.
    pub fn step(
        &mut self,
        world_transforms: &[Mat4],
        wind: &WindPhysicsState,
        dt_s: f32,
    ) -> Vec<(usize, Quat)> {
        if dt_s.is_finite() {
            let clamped = dt_s.clamp(0.0, MAX_ACCUMULATED_S);
            self.accumulator_s = (self.accumulator_s + clamped).min(MAX_ACCUMULATED_S);
        }
        let wind_force = if wind.current_wind_force.is_finite() {
            wind.current_wind_force
        } else {
            Vec3::ZERO
        };
        let env = StepEnv {
            dt: FIXED_SUBSTEP_S,
            wind_force,
            gravity: Vec3::new(0.0, -9.81 * wind.gravity_scale.get(), 0.0),
            damping_scale: wind.spring_damping.get(),
            stiffness_scale: wind.spring_stiffness_scale.get(),
        };
        self.advance_substeps(world_transforms, env);
        self.collect_overrides(world_transforms)
    }

    fn advance_substeps(&mut self, world_transforms: &[Mat4], env: StepEnv) {
        let substeps = vstrem_tokens::f32_to_u32_round_clamped(
            ((self.accumulator_s + 1e-6) / FIXED_SUBSTEP_S).floor(),
            6,
        );
        let substeps_f = f32::from(u8::try_from(substeps).unwrap_or(6));
        self.accumulator_s = FIXED_SUBSTEP_S
            .mul_add(-substeps_f, self.accumulator_s)
            .max(0.0);
        for _ in 0..substeps {
            for joint in &mut self.joints {
                if let Some(&parent_world) = world_transforms.get(joint.parent_node) {
                    step_single_joint(joint, parent_world, env);
                }
            }
        }
    }

    fn collect_overrides(&self, world_transforms: &[Mat4]) -> Vec<(usize, Quat)> {
        let mut overrides = Vec::with_capacity(self.joints.len());
        for joint in &self.joints {
            if let Some(&parent_world) = world_transforms.get(joint.parent_node)
                && let Some(rot) = compute_joint_rotation(joint, parent_world)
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

fn step_single_joint(joint: &mut SpringJointRuntime, parent_world: Mat4, env: StepEnv) {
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
    let dir = if delta == Vec3::ZERO {
        rest_world_dir
    } else {
        delta
    };
    let next_tail = head_pos + dir * joint.bone_length;
    if next_tail.is_finite() {
        joint.prev_tail = joint.current_tail;
        joint.current_tail = next_tail;
    }
}

fn compute_joint_rotation(joint: &SpringJointRuntime, parent_world: Mat4) -> Option<Quat> {
    if !joint.initialized {
        return Some(Quat::IDENTITY);
    }
    let head_pos = parent_world.transform_point3(Vec3::ZERO);
    let rest_world_dir = parent_world
        .transform_vector3(joint.rest_dir)
        .normalize_or_zero();
    let dir = (joint.current_tail - head_pos).normalize_or_zero();
    let rot = Quat::from_rotation_arc(rest_world_dir, dir);
    rot.is_finite().then(|| rot.normalize())
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Quat, Vec3};
    use vstrem_domain::{UnitFloat, WindPhysicsState};

    use super::{SpringBoneSolver, SpringJointDesc};

    #[test]
    fn fixed_substep_verlet_is_framerate_independent_and_finite() {
        let desc = [SpringJointDesc {
            parent_node: 0,
            rest_dir: Vec3::new(0.0, -1.0, 0.0),
            bone_length: 0.25,
            stiffness: UnitFloat::clamped(0.5),
            drag_force: UnitFloat::clamped(0.2),
            gravity_power: UnitFloat::ONE,
        }];
        let world = [Mat4::IDENTITY];
        let wind = WindPhysicsState {
            enabled: true,
            current_wind_force: Vec3::new(2.0, 0.0, 1.0),
            ..WindPhysicsState::default()
        };

        let mut solver_60 = SpringBoneSolver::from_topology(desc);
        let mut solver_120 = SpringBoneSolver::from_topology(desc);
        assert_eq!(solver_60.joint_count(), 1);

        let out_60 = solver_60.step(&world, &wind, 1.0 / 60.0);
        let out_sub1 = solver_120.step(&world, &wind, 1.0 / 120.0);
        assert_eq!(out_sub1.len(), 1);
        assert_eq!(out_sub1[0].0, 0);
        let out_120 = solver_120.step(&world, &wind, 1.0 / 120.0);
        assert_eq!(out_60.len(), 1);
        assert!(out_60[0].1.is_finite());
        assert_ne!(out_60[0].1, Quat::IDENTITY);
        assert!(out_60[0].1.to_axis_angle().1 > 1e-4);
        assert!(out_60[0].1.dot(out_120[0].1).abs() > 0.9999);

        // Zero / negative / NaN dt_s and out-of-bounds world_transforms do not advance or panic.
        let before = solver_60.step(&world, &wind, 0.0);
        assert_eq!(solver_60.step(&world, &wind, -0.5), before);
        assert_eq!(solver_60.step(&world, &wind, f32::NAN), before);
        assert_eq!(solver_60.step(&[], &wind, 0.02), []);

        // Accumulator below 1/120s waits until threshold is reached; NaN wind falls back to zero.
        let mut acc = SpringBoneSolver::from_topology(desc);
        let nan_wind = WindPhysicsState {
            current_wind_force: Vec3::NAN,
            gravity_scale: UnitFloat::ZERO,
            ..WindPhysicsState::default()
        };
        let s0 = acc.step(&world, &nan_wind, 0.004);
        assert_eq!(s0[0].1, Quat::IDENTITY);
        let _ = acc.step(&world, &wind, 0.005);
        let s2 = acc.step(&world, &wind, 0.05);
        assert!(s2[0].1.is_finite());
        assert_eq!(acc.step(&world, &wind, f32::NAN), s2);
    }
}
