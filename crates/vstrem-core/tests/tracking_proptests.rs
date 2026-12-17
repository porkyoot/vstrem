//! Property-based algebraic invariants for `vstrem_core::tracking` (1€ filter, pose, calibration, gaze).

use glam::{EulerRot, Mat4, Quat, Vec3};
use proptest::prelude::*;
use vstrem_core::reduce;
use vstrem_core::tracking::{
    BlendshapeCurve, OneEuroParams, OneEuroQuat, OneEuroScalar, OneEuroVec3, PoseConfig,
    extract_eye_gaze, extract_pose_from_matrix, map_blendshapes, split_head_neck_rotation,
};
use vstrem_domain::{
    AppEvent, AppState, ArkitBlendshape, CalibrationOffset, DeltaTime, DomainError, UnitFloat,
};

#[test]
fn live_osc_recalibration_and_blink_yield_resume_work_in_core_reducer() -> Result<(), DomainError> {
    let mut state = AppState::default();
    let raw_head = Quat::from_rotation_y(0.42).normalize();
    let neck = Quat::from_rotation_y(0.15).normalize();
    let eye = Quat::from_rotation_x(0.08).normalize();
    (state, _) = reduce(&state, AppEvent::SetHeadRotation(raw_head));
    (state, _) = reduce(&state, AppEvent::SetNeckRotation(neck));
    (state, _) = reduce(&state, AppEvent::SetLeftEyeRotation(eye));
    (state, _) = reduce(&state, AppEvent::SetRightEyeRotation(eye));
    assert!((state.motion.osc_head_target - raw_head).length() < 1e-5);
    assert!((state.motion.osc_neck_target - neck).length() < 1e-5);
    assert!((state.motion.left_eye_rotation - eye).length() < 1e-5);
    assert!((state.motion.right_eye_rotation - eye).length() < 1e-5);

    (state, _) = reduce(&state, AppEvent::RecalibratePose);
    (state, _) = reduce(&state, AppEvent::SetHeadRotation(raw_head));
    assert!((state.motion.osc_head_target.dot(Quat::IDENTITY).abs() - 1.0).abs() < 1e-5);

    // Live OSC blink suppresses procedural auto-blink until tracking_timeout_ms elapses.
    state.expression.tracking_timeout_ms = 500;
    state.expression.blink_timer_s = 0.05;
    (state, _) = reduce(
        &state,
        AppEvent::SetBlendshape {
            shape: ArkitBlendshape::EyeBlinkLeft,
            weight: UnitFloat::clamped(0.25),
        },
    );
    (state, _) = reduce(&state, AppEvent::Tick(DeltaTime::new(0.2)?));
    assert!(state.expression.osc_eye_override_s > 0.25);
    assert!((state.expression.blink_phase_s).abs() < f32::EPSILON);

    (state, _) = reduce(&state, AppEvent::Tick(DeltaTime::new(0.4)?));
    assert!((state.expression.osc_eye_override_s).abs() < f32::EPSILON);
    (state, _) = reduce(&state, AppEvent::Tick(DeltaTime::new(0.06)?));
    assert!(state.expression.blink_phase_s > 0.0);
    Ok(())
}

#[test]
fn one_euro_scalar_and_quat_match_analytical_reference_formulas() {
    use core::f32::consts::TAU;
    let alpha = |dt: f32, cutoff: f32| dt / (dt + 1.0 / (TAU * cutoff));

    let params = OneEuroParams::new(1.0, 0.5, 1.0);
    let mut sf = OneEuroScalar::new(params);
    assert!((sf.filter(1.0, 100) - 1.0).abs() < 1e-6);

    let dt = 0.05_f32;
    let a_d = alpha(dt, 1.0);
    let dx1 = (3.0 - 1.0) / dt;
    let dx_hat1 = dx1 * a_d;
    let a1 = alpha(dt, 0.5_f32.mul_add(dx_hat1.abs(), 1.0));
    let x1 = (3.0_f32 - 1.0).mul_add(a1, 1.0);
    let out1 = sf.filter(3.0, 150);
    assert!((out1 - x1).abs() < 1e-4);

    let dx2 = (2.0 - x1) / dt;
    let dx_hat2 = (dx2 - dx_hat1).mul_add(a_d, dx_hat1);
    let a2 = alpha(dt, 0.5_f32.mul_add(dx_hat2.abs(), 1.0));
    let x2 = (2.0 - x1).mul_add(a2, x1);
    let out2 = sf.filter(2.0, 200);
    assert!((out2 - x2).abs() < 1e-4);

    // Quaternion 1€ analytical check covering both positive and negative dot hemispheres.
    let mut qf = OneEuroQuat::new(params);
    let q0 = Quat::from_rotation_y(0.2).normalize();
    let q1 = Quat::from_rotation_y(0.8).normalize();
    assert!((qf.filter(q0, 100) - q0).length() < 1e-6);
    let ang1 = 2.0 * q0.dot(q1).clamp(-1.0, 1.0).acos();
    let sp1 = (ang1 / dt) * a_d;
    let qa1 = alpha(dt, 0.5_f32.mul_add(sp1.abs(), 1.0));
    let exp_q1 = q0.slerp(q1, qa1).normalize();
    let got_q1 = qf.filter(-q1, 150);
    assert!((got_q1 - exp_q1).length() < 1e-4);

    let q2 = Quat::from_rotation_y(0.5).normalize();
    let ang2 = 2.0 * exp_q1.dot(q2).clamp(-1.0, 1.0).acos();
    let sp2 = ((ang2 / dt) - sp1).mul_add(a_d, sp1);
    let qa2 = alpha(dt, 0.5_f32.mul_add(sp2.abs(), 1.0));
    let exp_q2 = exp_q1.slerp(q2, qa2).normalize();
    let got_q2 = qf.filter(q2, 200);
    assert!((got_q2 - exp_q2).length() < 1e-4);

    // Exact orthogonal boundary (dot == 0.0) must keep +q rather than flipping sign.
    let mut ortho = OneEuroQuat::new(params);
    assert_eq!(ortho.filter(Quat::IDENTITY, 0), Quat::IDENTITY);
    let orth_out = ortho.filter(Quat::from_xyzw(0.0, 1.0, 0.0, 0.0), 50);
    assert!(orth_out.y > 0.0);
}

proptest! {
    #[test]
    fn one_euro_scalar_stays_finite_and_bounded_on_arbitrary_dt_and_noise(
        samples in prop::collection::vec(-100.0_f32..100.0_f32, 2..40),
        dts in prop::collection::vec(0_u64..500_u64, 2..40),
        min_cutoff in 0.05_f32..20.0_f32,
        beta in 0.0_f32..1.0_f32,
    ) {
        let mut filter = OneEuroScalar::new(OneEuroParams::new(min_cutoff, beta, 1.0));
        let mut min_in = f32::INFINITY;
        let mut max_in = f32::NEG_INFINITY;
        let mut now_ms = 0_u64;
        for (&val, &dt) in samples.iter().zip(dts.iter()) {
            now_ms = now_ms.saturating_add(dt);
            min_in = min_in.min(val);
            max_in = max_in.max(val);
            let out = filter.filter(val, now_ms);
            prop_assert!(out.is_finite());
            prop_assert!(out >= min_in - 1e-3 && out <= max_in + 1e-3);
        }
    }

    #[test]
    fn one_euro_vec3_stays_finite_for_arbitrary_trajectories(
        xs in prop::collection::vec(-10.0_f32..10.0_f32, 2..20),
        ys in prop::collection::vec(-10.0_f32..10.0_f32, 2..20),
        zs in prop::collection::vec(-10.0_f32..10.0_f32, 2..20),
    ) {
        let mut filter = OneEuroVec3::new(OneEuroParams::default());
        for (i, ((&x, &y), &z)) in xs.iter().zip(ys.iter()).zip(zs.iter()).enumerate() {
            let now_ms = u64::try_from(i).unwrap_or(0).saturating_mul(33);
            let out = filter.filter(Vec3::new(x, y, z), now_ms);
            prop_assert!(out.is_finite());
        }
    }

    #[test]
    fn one_euro_quat_maintains_hemisphere_continuity_and_unit_norm(
        yaw0 in -1.2_f32..1.2_f32,
        pitch0 in -0.8_f32..0.8_f32,
        yaw1 in -1.2_f32..1.2_f32,
        pitch1 in -0.8_f32..0.8_f32,
        flip_sign in any::<bool>(),
        dt_ms in 1_u64..200_u64,
    ) {
        let mut filter = OneEuroQuat::new(OneEuroParams::new(1.5, 0.02, 1.0));
        let q0 = Quat::from_euler(EulerRot::YXZ, yaw0, pitch0, 0.0).normalize();
        let raw_q1 = Quat::from_euler(EulerRot::YXZ, yaw1, pitch1, 0.0).normalize();
        let q1 = if flip_sign { -raw_q1 } else { raw_q1 };
        let out0 = filter.filter(q0, 100);
        let out1 = filter.filter(q1, 100 + dt_ms);
        prop_assert!(out0.is_normalized());
        prop_assert!(out1.is_normalized());
        prop_assert!(out0.dot(out1) >= -1e-5);
    }

    #[test]
    fn calibration_offset_satisfies_identity_property(
        yaw in -1.5_f32..1.5_f32,
        pitch in -1.0_f32..1.0_f32,
        roll in -1.0_f32..1.0_f32,
        px in -2.0_f32..2.0_f32,
        py in -2.0_f32..2.0_f32,
        pz in -2.0_f32..2.0_f32,
    ) {
        let q = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll).normalize();
        let p = Vec3::new(px, py, pz);
        let cal = CalibrationOffset::capture(q, p);
        let id_rot = cal.apply_rotation(q);
        let id_pos = cal.apply_position(p);
        prop_assert!((id_rot.dot(Quat::IDENTITY).abs() - 1.0).abs() < 1e-4);
        prop_assert!(id_pos.length() < 1e-4);
    }

    #[test]
    fn mirror_x_negates_yaw_roll_and_x_while_preserving_pitch(
        yaw in -0.9_f32..0.9_f32,
        pitch in -0.6_f32..0.6_f32,
        roll in -0.5_f32..0.5_f32,
        tx in -0.3_f32..0.3_f32,
        ty in -0.3_f32..0.3_f32,
        tz in -0.3_f32..0.3_f32,
    ) {
        let mat = Mat4::from_rotation_translation(
            Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll),
            Vec3::new(tx, ty, tz),
        );
        let unmirrored = extract_pose_from_matrix(mat, &PoseConfig { mirror_x: false, ..PoseConfig::default() });
        let mirrored = extract_pose_from_matrix(mat, &PoseConfig { mirror_x: true, ..PoseConfig::default() });
        prop_assert!(unmirrored.is_some());
        prop_assert!(mirrored.is_some());
        if let (Some(u), Some(m)) = (unmirrored, mirrored) {
            prop_assert!((u.head_position.x + m.head_position.x).abs() < 1e-4);
            prop_assert!((u.head_position.y - m.head_position.y).abs() < 1e-4);
            prop_assert!((u.head_position.z - m.head_position.z).abs() < 1e-4);
            let (uy, up, ur) = (u.head_rotation * u.neck_rotation).to_euler(EulerRot::YXZ);
            let (my, mp, mr) = (m.head_rotation * m.neck_rotation).to_euler(EulerRot::YXZ);
            prop_assert!((uy + my).abs() < 1e-3);
            prop_assert!((up - mp).abs() < 1e-3);
            prop_assert!((ur + mr).abs() < 1e-3);
        }
    }

    #[test]
    fn head_neck_split_recombines_and_gaze_is_always_unit_length(
        yaw in -0.9_f32..0.9_f32,
        pitch in -0.6_f32..0.6_f32,
        ratio in 0.0_f32..1.0_f32,
        raw_val in -0.5_f32..1.5_f32,
    ) {
        let cfg = PoseConfig {
            mirror_x: false,
            head_split_ratio: ratio,
            ..PoseConfig::default()
        };
        let q = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0).normalize();
        let (head, neck) = split_head_neck_rotation(q, &cfg);
        let recombined = (head * neck).normalize();
        prop_assert!((recombined.dot(q).abs() - 1.0).abs() < 1e-3);

        let raw_scores = [raw_val; 52];
        let mapped = map_blendshapes(&raw_scores, &BlendshapeCurve::default());
        let gaze = extract_eye_gaze(&mapped, 0.35);
        prop_assert!(gaze.left_eye.is_normalized());
        prop_assert!(gaze.right_eye.is_normalized());
    }
}
