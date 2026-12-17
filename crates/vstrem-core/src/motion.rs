//! Pure 6DoF pose fusion, organic idle sway, breathing oscillator, and OSC timeout recovery.

use core::f32::consts::TAU;

use glam::{EulerRot, Quat, Vec3};
use vstrem_domain::{AppEvent, CalibrationOffset, MotionState, OscStatus, UnitFloat};

const ROOT_POS_LIMIT_M: f32 = 10.0;
const IDLE_SWAY_RATE_HZ: f32 = 0.12;
const OSC_DECAY_RATE: f32 = 3.0;
const POSE_SMOOTH_RATE: f32 = 14.0;
const QUAT_EPS_SQ: f32 = 1.0 / 1_048_576.0;

fn sanitize_quat(q: Quat) -> Quat {
    if q.is_finite() && q.length_squared() > QUAT_EPS_SQ {
        q.normalize()
    } else {
        Quat::IDENTITY
    }
}

/// Applies a motion-domain [`AppEvent`] to [`MotionState`], returning `Some(event)` if unhandled.
pub(crate) fn apply_event(motion: &mut MotionState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::SetHeadRotation(rot) => set_head_rotation(motion, rot),
        AppEvent::SetNeckRotation(rot) => {
            motion.osc_neck_target = sanitize_quat(rot);
            motion.osc_silence_s = 0.0;
        }
        AppEvent::SetLeftEyeRotation(rot) => motion.left_eye_rotation = sanitize_quat(rot),
        AppEvent::SetRightEyeRotation(rot) => motion.right_eye_rotation = sanitize_quat(rot),
        AppEvent::SetRootPose { position, rotation } => set_root_pose(motion, position, rotation),
        AppEvent::SetOscStatus(status) => motion.osc_status = status,
        AppEvent::SetBreathing { rate_hz, amplitude } => set_breathing(motion, rate_hz, amplitude),
        AppEvent::RecalibratePose => recalibrate(motion),
        other => return Some(other),
    }
    None
}

fn set_head_rotation(motion: &mut MotionState, rotation: Quat) {
    let raw = sanitize_quat(rotation);
    motion.raw_head_rotation = raw;
    motion.osc_head_target = motion.calibration.apply_rotation(raw);
    motion.osc_silence_s = 0.0;
}

fn set_root_pose(motion: &mut MotionState, position: Vec3, rotation: Quat) {
    if position.is_finite() {
        let clamped = position.clamp(
            Vec3::splat(-ROOT_POS_LIMIT_M),
            Vec3::splat(ROOT_POS_LIMIT_M),
        );
        motion.raw_root_position = clamped;
        motion.osc_root_target = motion.calibration.apply_position(clamped);
    }
    motion.osc_root_rotation_target = sanitize_quat(rotation);
    motion.osc_silence_s = 0.0;
}

const fn set_breathing(motion: &mut MotionState, rate_hz: f32, amplitude: UnitFloat) {
    if rate_hz.is_finite() {
        motion.breathing_rate_hz = rate_hz.clamp(0.05, 2.0);
    }
    motion.breathing_amplitude = amplitude;
}

fn recalibrate(motion: &mut MotionState) {
    motion.calibration =
        CalibrationOffset::capture(motion.raw_head_rotation, motion.raw_root_position);
    motion.root_position = Vec3::ZERO;
    motion.root_rotation = Quat::IDENTITY;
    motion.head_rotation = Quat::IDENTITY;
    motion.neck_rotation = Quat::IDENTITY;
    motion.left_eye_rotation = Quat::IDENTITY;
    motion.right_eye_rotation = Quat::IDENTITY;
    motion.osc_head_target = Quat::IDENTITY;
    motion.osc_neck_target = Quat::IDENTITY;
    motion.osc_root_target = Vec3::ZERO;
    motion.osc_root_rotation_target = Quat::IDENTITY;
    motion.osc_silence_s = 0.0;
}

/// Evaluates the current normalized breathing chest-expansion scalar in `[-1.0, 1.0]`.
#[must_use]
pub fn breathing_wave(motion: &MotionState) -> f32 {
    motion.breathing_phase_rad.sin() * motion.breathing_amplitude.get()
}

/// Advances breathing, idle sway, OSC timeout decay, and 6DoF pose fusion by `dt_s` seconds.
pub fn tick(motion: &mut MotionState, dt_s: f32, reduced_motion: bool) {
    if !dt_s.is_finite() || dt_s <= 0.0 {
        return;
    }
    let dt = dt_s.min(10.0);
    let breath_hz = motion.breathing_rate_hz.clamp(0.05, 2.0);
    motion.breathing_phase_rad = (TAU * breath_hz)
        .mul_add(dt, motion.breathing_phase_rad)
        .rem_euclid(TAU);
    motion.idle_phase_rad = (TAU * IDLE_SWAY_RATE_HZ)
        .mul_add(dt, motion.idle_phase_rad)
        .rem_euclid(TAU);
    motion.osc_silence_s = (motion.osc_silence_s + dt).min(60.0);

    apply_osc_timeout(motion, dt);

    let sway = if reduced_motion {
        Quat::IDENTITY
    } else {
        let p = motion.idle_phase_rad;
        Quat::from_euler(
            EulerRot::YXZ,
            p.sin() * 0.04,
            (p * 0.7).cos() * 0.02,
            (p * 0.5).sin() * 0.015,
        )
    };
    let breath_lift = if reduced_motion {
        Vec3::ZERO
    } else {
        Vec3::new(0.0, breathing_wave(motion) * 0.015, 0.0)
    };

    let target_head = sanitize_quat(motion.osc_head_target * sway);
    let target_root_pos = motion.osc_root_target + breath_lift;
    let target_root_rot = sanitize_quat(motion.osc_root_rotation_target);

    let alpha = if reduced_motion {
        1.0
    } else {
        (1.0 - (-dt * POSE_SMOOTH_RATE).exp()).clamp(0.0, 1.0)
    };

    motion.head_rotation = motion.head_rotation.slerp(target_head, alpha);
    motion.neck_rotation = motion
        .neck_rotation
        .slerp(sanitize_quat(motion.osc_neck_target), alpha);
    motion.root_position = motion.root_position.lerp(target_root_pos, alpha);
    motion.root_rotation = motion.root_rotation.slerp(target_root_rot, alpha);
}

fn apply_osc_timeout(motion: &mut MotionState, dt_s: f32) {
    let timeout = motion.osc_timeout_s.max(0.1);
    if motion.osc_silence_s < timeout {
        return;
    }
    if let OscStatus::Receiving { port } = motion.osc_status {
        motion.osc_status = OscStatus::Listening { port };
    }
    let decay = (1.0 - (-dt_s * OSC_DECAY_RATE).exp()).clamp(0.0, 1.0);
    motion.osc_head_target = motion.osc_head_target.slerp(Quat::IDENTITY, decay);
    motion.osc_neck_target = motion.osc_neck_target.slerp(Quat::IDENTITY, decay);
    motion.osc_root_target = motion.osc_root_target.lerp(Vec3::ZERO, decay);
    motion.osc_root_rotation_target = motion.osc_root_rotation_target.slerp(Quat::IDENTITY, decay);
}

#[cfg(test)]
mod tests {
    use core::f32::consts::TAU;
    use glam::{EulerRot, Quat, Vec3};
    use vstrem_domain::{MotionState, OscStatus, UnitFloat};

    use super::{
        IDLE_SWAY_RATE_HZ, OSC_DECAY_RATE, POSE_SMOOTH_RATE, ROOT_POS_LIMIT_M, apply_event,
        breathing_wave, recalibrate, sanitize_quat, set_breathing, set_head_rotation,
        set_root_pose, tick,
    };

    #[test]
    fn sanitize_breathing_and_exact_idle_sway_fusion() {
        assert_eq!(
            sanitize_quat(Quat::from_xyzw(f32::INFINITY, 1.0, 0.0, 0.0)),
            Quat::IDENTITY
        );
        assert_eq!(
            sanitize_quat(Quat::from_xyzw(1.0 / 1024.0, 0.0, 0.0, 0.0)),
            Quat::IDENTITY
        );

        let mut state = MotionState::default();
        tick(&mut state, f32::NAN, false);
        assert!((state.breathing_phase_rad).abs() < f32::EPSILON);

        let dt = 0.5_f32;
        tick(&mut state, dt, false);
        let expected_breath = (TAU * 0.25 * dt).sin() * 0.25;
        assert!((breathing_wave(&state) - expected_breath).abs() < 1e-5);

        let p = (TAU * IDLE_SWAY_RATE_HZ * dt).rem_euclid(TAU);
        assert!((state.idle_phase_rad - p).abs() < 1e-5);
        let sway = Quat::from_euler(
            EulerRot::YXZ,
            p.sin() * 0.04,
            (p * 0.7).cos() * 0.02,
            (p * 0.5).sin() * 0.015,
        );
        let alpha = 1.0 - (-dt * POSE_SMOOTH_RATE).exp();
        let expected_head = Quat::IDENTITY.slerp(sway, alpha);
        let expected_y = expected_breath * 0.015 * alpha;
        assert!((state.head_rotation - expected_head).length() < 1e-5);
        assert!((state.root_position.y - expected_y).abs() < 1e-5);
    }

    #[test]
    fn osc_root_pose_clamps_and_timeout_decays_exact_boundary() {
        let mut state = MotionState::default();
        assert!(
            apply_event(
                &mut state,
                vstrem_domain::AppEvent::SetOscStatus(OscStatus::Receiving { port: 9000 })
            )
            .is_none()
        );
        let target_rot = Quat::from_rotation_y(0.8);
        set_head_rotation(&mut state, target_rot);
        assert!((state.osc_head_target - target_rot).length() < 1e-5);
        set_root_pose(
            &mut state,
            Vec3::new(-20.0, 2.0, 0.0),
            Quat::from_rotation_z(0.5),
        );
        assert!((state.osc_root_target.x - (-ROOT_POS_LIMIT_M)).abs() < 1e-5);

        // Exact timeout boundary triggers decay immediately.
        state.osc_silence_s = 1.4;
        tick(&mut state, 0.1, true);
        assert_eq!(state.osc_status, OscStatus::Listening { port: 9000 });
        let decay = 1.0 - (-0.1_f32 * OSC_DECAY_RATE).exp();
        let expected_x = -ROOT_POS_LIMIT_M * (1.0 - decay);
        assert!((state.osc_root_target.x - expected_x).abs() < 1e-3);
        assert!((state.root_position.x - expected_x).abs() < 1e-3);

        set_breathing(&mut state, 5.0, UnitFloat::clamped(0.6));
        assert!((state.breathing_rate_hz - 2.0).abs() < f32::EPSILON);
        assert!((state.breathing_amplitude.get() - 0.6).abs() < f32::EPSILON);
        set_breathing(&mut state, f32::NAN, UnitFloat::clamped(0.4));
        assert!((state.breathing_rate_hz - 2.0).abs() < f32::EPSILON);

        recalibrate(&mut state);
        assert_eq!(state.root_position, Vec3::ZERO);
        assert_eq!(state.root_rotation, Quat::IDENTITY);
        assert_eq!(state.head_rotation, Quat::IDENTITY);
        assert_eq!(state.osc_head_target, Quat::IDENTITY);
        assert_eq!(state.osc_root_target, Vec3::ZERO);
        assert_eq!(state.osc_root_rotation_target, Quat::IDENTITY);
        assert!((state.osc_silence_s).abs() < f32::EPSILON);
    }
}
