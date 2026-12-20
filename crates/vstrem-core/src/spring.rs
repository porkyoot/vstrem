//! Deterministic fixed-substep Verlet `SpringBone` solver driven by wind and gravity.

use glam::{Mat4, Quat, Vec3};
pub use vstrem_domain::Spring1D;
use vstrem_domain::{SpringBoneGroup, UnitFloat, WindPhysicsState};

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
    /// Optional studio `SpringBoneGroup` index (`0` = primary/hair group).
    pub group_index: usize,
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
    group_index: usize,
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
                group_index: desc.group_index,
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

    /// Advances all `SpringBone` chains using fixed `1/120` s substeps.
    pub fn step(
        &mut self,
        world_transforms: &[Mat4],
        wind: &WindPhysicsState,
        dt_s: f32,
    ) -> Vec<(usize, Quat)> {
        self.step_with_groups(world_transforms, wind, &[], dt_s)
    }

    /// Advances all `SpringBone` chains with per-group `screen-05` overrides.
    pub fn step_with_groups(
        &mut self,
        world_transforms: &[Mat4],
        wind: &WindPhysicsState,
        groups: &[SpringBoneGroup],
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
        self.advance_substeps(world_transforms, groups, env);
        self.collect_overrides(world_transforms)
    }

    fn advance_substeps(
        &mut self,
        world_transforms: &[Mat4],
        groups: &[SpringBoneGroup],
        env: StepEnv,
    ) {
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
                    let eff = apply_group_env(env, groups.get(joint.group_index));
                    step_single_joint(joint, parent_world, eff);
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

fn apply_group_env(env: StepEnv, group: Option<&SpringBoneGroup>) -> StepEnv {
    let Some(g) = group else {
        return env;
    };
    StepEnv {
        wind_force: if g.affected_by_wind {
            env.wind_force
        } else {
            Vec3::ZERO
        },
        gravity: env.gravity * g.gravity.get(),
        damping_scale: (env.damping_scale * g.damping.get()).clamp(0.0, 1.0),
        stiffness_scale: (env.stiffness_scale * g.stiffness.get()).clamp(0.0, 1.0),
        ..env
    }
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
