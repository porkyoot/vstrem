//! Per-group `SpringBoneGroup` override tests for `vstrem_core::spring::SpringBoneSolver`.

use glam::{Mat4, Vec3};
use vstrem_core::spring::{SpringBoneSolver, SpringJointDesc};
use vstrem_domain::{SpringBoneGroup, UnitFloat, WindPhysicsState};

const fn base_desc(rest_dir: Vec3, gravity_power: UnitFloat) -> [SpringJointDesc; 1] {
    [SpringJointDesc {
        parent_node: 0,
        rest_dir,
        bone_length: 0.25,
        stiffness: UnitFloat::clamped(0.5),
        drag_force: UnitFloat::clamped(0.2),
        gravity_power,
        group_index: 0,
    }]
}

fn step_two(desc: [SpringJointDesc; 1], wind: &WindPhysicsState, group: &SpringBoneGroup) -> f32 {
    let world = [Mat4::IDENTITY];
    let groups = [group.clone()];
    let mut solver = SpringBoneSolver::from_topology(desc);
    assert_eq!(
        solver
            .step_with_groups(&world, wind, &groups, 1.0 / 60.0)
            .len(),
        1
    );
    solver.step_with_groups(&world, wind, &groups, 1.0 / 60.0)[0]
        .1
        .to_axis_angle()
        .1
}

#[test]
fn group_overrides_gate_wind_and_scale_stiffness_and_damping() {
    let desc = base_desc(Vec3::new(0.0, 1.0, 0.0), UnitFloat::ZERO);
    let wind = WindPhysicsState {
        enabled: true,
        current_wind_force: Vec3::new(8.0, 0.0, 0.0),
        gravity_scale: UnitFloat::ONE,
        spring_damping: UnitFloat::clamped(0.5),
        spring_stiffness_scale: UnitFloat::clamped(0.5),
        ..WindPhysicsState::default()
    };
    let blocked = SpringBoneGroup {
        name: "Hair".to_owned(),
        stiffness: UnitFloat::ONE,
        damping: UnitFloat::ONE,
        gravity: UnitFloat::ZERO,
        affected_by_wind: false,
    };
    assert!(step_two(desc, &wind, &blocked) < 1e-4);

    let allowed = SpringBoneGroup {
        affected_by_wind: true,
        stiffness: UnitFloat::clamped(0.5),
        damping: UnitFloat::clamped(0.5),
        gravity: UnitFloat::clamped(0.5),
        ..blocked
    };
    let angle_a = step_two(desc, &wind, &allowed);
    assert!(angle_a > 1e-3);

    let stiff = SpringBoneGroup {
        stiffness: UnitFloat::clamped(0.95),
        ..allowed.clone()
    };
    assert!(step_two(desc, &wind, &stiff) < angle_a);

    let damped = SpringBoneGroup {
        damping: UnitFloat::clamped(0.95),
        ..allowed
    };
    assert!(step_two(desc, &wind, &damped) < angle_a);
}

#[test]
fn group_overrides_scale_gravity_monotonically() {
    let desc = base_desc(Vec3::new(0.0, 0.0, 1.0), UnitFloat::ONE);
    let no_wind = WindPhysicsState {
        enabled: true,
        current_wind_force: Vec3::ZERO,
        gravity_scale: UnitFloat::ONE,
        spring_damping: UnitFloat::clamped(0.5),
        spring_stiffness_scale: UnitFloat::clamped(0.5),
        ..WindPhysicsState::default()
    };
    let g0 = SpringBoneGroup {
        name: "Hair".to_owned(),
        stiffness: UnitFloat::clamped(0.5),
        damping: UnitFloat::clamped(0.5),
        gravity: UnitFloat::ZERO,
        affected_by_wind: true,
    };
    let g_half = SpringBoneGroup {
        gravity: UnitFloat::clamped(0.5),
        ..g0.clone()
    };
    let g_full = SpringBoneGroup {
        gravity: UnitFloat::ONE,
        ..g0.clone()
    };
    let a0 = step_two(desc, &no_wind, &g0);
    let a1 = step_two(desc, &no_wind, &g_half);
    let a2 = step_two(desc, &no_wind, &g_full);
    assert!(a1 > a0 + 1e-4);
    assert!(a2 > a1 + 1e-4);
}
