//! Analytical oracle and multi-joint tests for `vstrem_core::spring::SpringBoneSolver`.

use glam::{Mat4, Quat, Vec3};
use proptest::prelude::*;
use vstrem_core::spring::{SpringBoneSolver, SpringJointDesc};
use vstrem_domain::{UnitFloat, WindPhysicsState};

fn analytical_oracle_quat(head: Vec3, wind_force: Vec3) -> Quat {
    let dt = 1.0_f32 / 120.0;
    let rest_dir = Vec3::new(0.0, 0.0, 1.0);
    let mut cur = head + rest_dir * 0.5;
    let mut prev = cur;
    let damping = 0.4_f32.mul_add(-0.5, 1.0);
    let stiff = rest_dir * (0.9 * 0.9 * 12.0);
    let ext = Vec3::new(0.0, -9.81 * 0.5, 0.0) * 0.8 + wind_force * 2.5 + stiff;
    for _ in 0..60 {
        let next_raw = cur + (cur - prev) * damping + ext * (dt * dt);
        let next = head + (next_raw - head).normalize() * 0.5;
        prev = cur;
        cur = next;
    }
    Quat::from_rotation_arc(rest_dir, (cur - head).normalize()).normalize()
}

#[test]
fn verlet_step_matches_analytical_oracle_and_handles_edge_cases() {
    let j0 = SpringJointDesc {
        parent_node: 0,
        rest_dir: Vec3::new(0.0, 0.0, 1.0),
        bone_length: 0.5,
        stiffness: UnitFloat::clamped(0.9),
        drag_force: UnitFloat::clamped(0.4),
        gravity_power: UnitFloat::clamped(0.8),
        group_index: 0,
    };
    let j1 = SpringJointDesc {
        parent_node: 1,
        rest_dir: Vec3::ZERO,
        bone_length: 0.2,
        stiffness: UnitFloat::ONE,
        drag_force: UnitFloat::ZERO,
        gravity_power: UnitFloat::ZERO,
        group_index: 1,
    };
    let mut solver = SpringBoneSolver::from_topology([j0, j1]);
    assert_eq!(solver.joint_count(), 2);

    let head = Vec3::new(0.2, 1.0, -0.1);
    let world = [Mat4::from_translation(head), Mat4::IDENTITY];
    let wind = WindPhysicsState {
        enabled: true,
        current_wind_force: Vec3::new(1.5, 0.2, -0.8),
        gravity_scale: UnitFloat::clamped(0.5),
        spring_damping: UnitFloat::clamped(0.5),
        spring_stiffness_scale: UnitFloat::clamped(0.9),
        ..WindPhysicsState::default()
    };

    let out_single = solver.step(&world, &wind, 1.0 / 120.0);
    assert_eq!(solver.step(&world, &wind, f32::INFINITY), out_single);

    let mut out = out_single;
    for _ in 0..59 {
        out = solver.step(&world, &wind, 1.0 / 120.0);
    }
    assert_eq!(out.len(), 2);
    assert_eq!(out[1].1, Quat::IDENTITY);
    let expected_q = analytical_oracle_quat(head, wind.current_wind_force);
    assert!((out[0].1.dot(expected_q).abs() - 1.0).abs() < 1e-6);
}

#[test]
fn spring_solver_handles_teleported_parent_zero_length_dir() {
    let j0 = SpringJointDesc {
        parent_node: 0,
        rest_dir: Vec3::new(0.0, 0.0, 1.0),
        bone_length: 0.5,
        stiffness: UnitFloat::clamped(0.9),
        drag_force: UnitFloat::clamped(0.4),
        gravity_power: UnitFloat::clamped(0.8),
        group_index: 0,
    };
    let wind = WindPhysicsState {
        gravity_scale: UnitFloat::ZERO,
        ..WindPhysicsState::default()
    };
    let mut snap = SpringBoneSolver::from_topology([j0]);
    assert_eq!(snap.step(&[Mat4::IDENTITY], &wind, 1.0 / 120.0).len(), 1);
    let moved = snap.step(
        &[Mat4::from_translation(Vec3::new(0.0, 0.0, 0.5))],
        &wind,
        0.0,
    );
    assert_eq!(moved[0].1, Quat::IDENTITY);

    let mut eps_solver = SpringBoneSolver::from_topology([j0]);
    let eps_wind = WindPhysicsState {
        current_wind_force: Vec3::new(0.0, -50.0, 0.0),
        gravity_scale: UnitFloat::ONE,
        ..WindPhysicsState::default()
    };
    let r1 = eps_solver.step(&[Mat4::IDENTITY], &eps_wind, (1.0 / 120.0) - 5e-7);
    assert_ne!(r1[0].1, Quat::IDENTITY);
}

#[test]
fn fixed_substep_verlet_is_framerate_independent_and_finite() {
    let desc = [SpringJointDesc {
        parent_node: 0,
        rest_dir: Vec3::new(0.0, -1.0, 0.0),
        bone_length: 0.25,
        stiffness: UnitFloat::clamped(0.5),
        drag_force: UnitFloat::clamped(0.2),
        gravity_power: UnitFloat::ONE,
        group_index: 0,
    }];
    let world = [Mat4::IDENTITY];
    let wind = WindPhysicsState {
        enabled: true,
        current_wind_force: Vec3::new(2.0, 0.0, 1.0),
        ..WindPhysicsState::default()
    };
    let mut solver_60 = SpringBoneSolver::from_topology(desc);
    let mut solver_120 = SpringBoneSolver::from_topology(desc);
    let out_60 = solver_60.step(&world, &wind, 1.0 / 60.0);
    assert_eq!(solver_120.step(&world, &wind, 1.0 / 120.0).len(), 1);
    let out_120 = solver_120.step(&world, &wind, 1.0 / 120.0);
    assert!(out_60[0].1.dot(out_120[0].1).abs() > 0.9999);
    let before = solver_60.step(&world, &wind, 0.0);
    assert_eq!(solver_60.step(&world, &wind, -0.5), before);
    assert_eq!(solver_60.step(&world, &wind, f32::NAN), before);
    assert_eq!(solver_60.step(&[], &wind, 0.02), []);
    let mut acc = SpringBoneSolver::from_topology(desc);
    let nan_wind = WindPhysicsState {
        current_wind_force: Vec3::NAN,
        gravity_scale: UnitFloat::ZERO,
        ..WindPhysicsState::default()
    };
    assert_eq!(acc.step(&world, &nan_wind, 0.004)[0].1, Quat::IDENTITY);
    assert_eq!(acc.step(&world, &wind, 0.005).len(), 1);
    let s2 = acc.step(&world, &wind, 0.05);
    assert!(s2[0].1.is_finite());
    assert_eq!(acc.step(&world, &wind, f32::NAN), s2);
}

proptest! {
    #[test]
    fn spring_solver_remains_finite_and_normalized_under_erratic_dt(
        dts in prop::collection::vec(
            prop_oneof![
                0.0_f32..=1.0_f32,
                -0.5_f32..0.0_f32,
                Just(f32::NAN),
                Just(f32::INFINITY),
                Just(f32::NEG_INFINITY),
            ],
            1..24,
        ),
        wx in -20.0_f32..=20.0_f32,
        wy in -20.0_f32..=20.0_f32,
        wz in -20.0_f32..=20.0_f32,
    ) {
        let j0 = SpringJointDesc {
            parent_node: 0,
            rest_dir: Vec3::new(0.0, 0.0, 1.0),
            bone_length: 0.4,
            stiffness: UnitFloat::clamped(0.75),
            drag_force: UnitFloat::clamped(0.35),
            gravity_power: UnitFloat::clamped(0.6),
            group_index: 0,
        };
        let mut solver = SpringBoneSolver::from_topology([j0]);
        let world = [Mat4::from_translation(Vec3::new(0.0, 1.2, 0.0))];
        let wind = WindPhysicsState {
            enabled: true,
            current_wind_force: Vec3::new(wx, wy, wz),
            gravity_scale: UnitFloat::ONE,
            spring_damping: UnitFloat::clamped(0.5),
            spring_stiffness_scale: UnitFloat::ONE,
            ..WindPhysicsState::default()
        };
        for dt in dts {
            let out = solver.step(&world, &wind, dt);
            prop_assert_eq!(out.len(), 1);
            let q = out[0].1;
            prop_assert!(q.is_finite());
            prop_assert!(q.is_normalized());
        }
    }
}
