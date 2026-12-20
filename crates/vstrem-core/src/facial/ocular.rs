//! Biological ocular & micro-expression dynamics for `vstrem-core`.
//!
//! Provides palpebral fissure coupling, Duchenne squint, deterministic PRNG micro-saccades,
//! and vergence-safe eye bones.

use glam::{EulerRot, Quat};
use vstrem_domain::{AppState, ArkitBlendshape, GazeMode, TrackingProfile, UnitFloat};

use super::envelope::{EnvelopeTau, asymmetric_envelope};

const MAX_EYE_YAW_RAD: f32 = 0.42;
const MAX_EYE_PITCH_RAD: f32 = 0.30;
const MAX_OUTWARD_DIVERGENCE_RAD: f32 = 0.02;
const SACCADE_TIMEOUT_MS: u32 = 1_000;
const SACCADE_DECAY_TAU_MS: f32 = 120.0;

/// Advances asymmetric envelopes, eyelid-gaze coupling, Duchenne squint, deterministic
/// micro-saccades, and vergence-safe eye bone rotations by `dt_ms` milliseconds.
pub fn tick_ocular_dynamics(state: &mut AppState, dt_ms: u32) {
    if dt_ms == 0 {
        return;
    }
    state.facial.gaze_silence_ms = state
        .facial
        .gaze_silence_ms
        .saturating_add(dt_ms)
        .min(60_000);
    let tau = profile_envelope_tau(state.facial.profile, state.reduced_motion);

    let blink_left_raw = get_shape(state, ArkitBlendshape::EyeBlinkLeft);
    let blink_right_raw = get_shape(state, ArkitBlendshape::EyeBlinkRight);
    let mouth_closed_raw = state.facial.mouth_closed.get();

    state.facial.env_blink_left = UnitFloat::clamped(asymmetric_envelope(
        state.facial.env_blink_left.get(),
        blink_left_raw,
        dt_ms,
        tau,
    ));
    state.facial.env_blink_right = UnitFloat::clamped(asymmetric_envelope(
        state.facial.env_blink_right.get(),
        blink_right_raw,
        dt_ms,
        tau,
    ));
    state.facial.env_mouth_closed = UnitFloat::clamped(asymmetric_envelope(
        state.facial.env_mouth_closed.get(),
        mouth_closed_raw,
        dt_ms,
        tau,
    ));

    if state.facial.profile != TrackingProfile::Raw {
        apply_downward_palpebral_droop(state);
    }
    advance_micro_saccades(state, dt_ms);
    apply_vergence_safe_eye_bones(state);
}

const fn profile_envelope_tau(profile: TrackingProfile, reduced_motion: bool) -> EnvelopeTau {
    if reduced_motion || matches!(profile, TrackingProfile::Raw) {
        return EnvelopeTau {
            attack_ms: 0.0,
            release_ms: 0.0,
        };
    }
    match profile {
        TrackingProfile::Lifelike => EnvelopeTau {
            attack_ms: 15.0,
            release_ms: 55.0,
        },
        TrackingProfile::Cinematic => EnvelopeTau {
            attack_ms: 25.0,
            release_ms: 85.0,
        },
        TrackingProfile::Raw => EnvelopeTau {
            attack_ms: 0.0,
            release_ms: 0.0,
        },
    }
}

fn apply_downward_palpebral_droop(state: &mut AppState) {
    let k = state.facial.eyelid_coupling.get();
    let eye_y = f32::midpoint(
        state.facial.eye_left_y.get(),
        state.facial.eye_right_y.get(),
    );
    let droop = (-eye_y).max(0.0) * k;
    let bl = (state.facial.env_blink_left.get() + droop).clamp(0.0, 1.0);
    let br = (state.facial.env_blink_right.get() + droop).clamp(0.0, 1.0);
    state.facial.env_blink_left = UnitFloat::clamped(bl);
    state.facial.env_blink_right = UnitFloat::clamped(br);
}

fn advance_micro_saccades(state: &mut AppState, dt_ms: u32) {
    let live_gaze = state.facial.gaze_silence_ms < SACCADE_TIMEOUT_MS;
    if !state.facial.saccades_enabled
        || state.facial.profile == TrackingProfile::Raw
        || state.reduced_motion
        || live_gaze
    {
        state.facial.saccade_offset_x = 0.0;
        state.facial.saccade_offset_y = 0.0;
        return;
    }
    let dt = f32::from(u16::try_from(dt_ms.min(60_000)).unwrap_or(60_000));
    let decay = (-dt / SACCADE_DECAY_TAU_MS).exp();
    state.facial.saccade_offset_x *= decay;
    state.facial.saccade_offset_y *= decay;

    if state.facial.saccade_timer_ms <= dt_ms {
        let rx = state.rng.next_unit_f32().mul_add(2.0, -1.0);
        let ry = state.rng.next_unit_f32().mul_add(2.0, -1.0);
        let amp = 0.026_f32;
        state.facial.saccade_offset_x = rx * amp;
        state.facial.saccade_offset_y = ry * amp * 0.6;
        let jitter_ms = u32::try_from(state.rng.next_u64() % 1_401)
            .unwrap_or(400)
            .saturating_add(400);
        state.facial.saccade_timer_ms = jitter_ms;
    } else {
        state.facial.saccade_timer_ms -= dt_ms;
    }
}

struct EyeGazeAngles {
    left_x: f32,
    right_x: f32,
    left_y: f32,
    right_y: f32,
}

fn apply_vergence_safe_eye_bones(state: &mut AppState) {
    let live_gaze = state.facial.gaze_silence_ms < SACCADE_TIMEOUT_MS;
    let angles = match state.tracking_tuning.gaze_mode {
        GazeMode::Cursor => {
            let cursor = state.peripheral_rig.mouse_position;
            EyeGazeAngles {
                left_x: cursor.x.clamp(-1.0, 1.0) * MAX_EYE_YAW_RAD,
                right_x: cursor.x.clamp(-1.0, 1.0) * MAX_EYE_YAW_RAD,
                left_y: -cursor.y.clamp(-1.0, 1.0) * MAX_EYE_PITCH_RAD,
                right_y: -cursor.y.clamp(-1.0, 1.0) * MAX_EYE_PITCH_RAD,
            }
        }
        GazeMode::Camera if live_gaze => EyeGazeAngles {
            left_x: state.facial.eye_left_x.get() * MAX_EYE_YAW_RAD,
            right_x: state.facial.eye_right_x.get() * MAX_EYE_YAW_RAD,
            left_y: state.facial.eye_left_y.get() * MAX_EYE_PITCH_RAD,
            right_y: state.facial.eye_right_y.get() * MAX_EYE_PITCH_RAD,
        },
        GazeMode::MicroSaccades | GazeMode::Camera => EyeGazeAngles {
            left_x: state.facial.saccade_offset_x,
            right_x: state.facial.saccade_offset_x,
            left_y: state.facial.saccade_offset_y,
            right_y: state.facial.saccade_offset_y,
        },
    };
    let (left_yaw, right_yaw) = clamp_vergence(angles.left_x, angles.right_x);
    state.motion.left_eye_rotation =
        Quat::from_euler(EulerRot::YXZ, left_yaw, -angles.left_y, 0.0).normalize();
    state.motion.right_eye_rotation =
        Quat::from_euler(EulerRot::YXZ, right_yaw, -angles.right_y, 0.0).normalize();
}

/// Clamps `(left_yaw, right_yaw)` so eyes never diverge outward past parallel gaze beyond
/// `MAX_OUTWARD_DIVERGENCE_RAD`.
#[must_use]
pub fn clamp_vergence(left_yaw: f32, right_yaw: f32) -> (f32, f32) {
    let lx = left_yaw.clamp(-MAX_EYE_YAW_RAD, MAX_EYE_YAW_RAD);
    let rx = right_yaw.clamp(-MAX_EYE_YAW_RAD, MAX_EYE_YAW_RAD);
    let excess = ((rx - lx) - MAX_OUTWARD_DIVERGENCE_RAD).max(0.0) * 0.5;
    (lx + excess, rx - excess)
}

const fn get_shape(state: &AppState, shape: ArkitBlendshape) -> f32 {
    state.expression.tracked_blendshapes.get(shape).get()
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppState, ArkitBlendshape, SignedUnitFloat};

    use super::super::effective::resolve_effective_blendshapes;
    use super::{clamp_vergence, tick_ocular_dynamics};

    #[test]
    fn upward_gaze_adds_eye_wide_and_vergence_clamps_divergence() {
        let mut state = AppState::default();
        state.facial.eye_left_y = SignedUnitFloat::clamped(1.0);
        state.facial.eye_right_y = SignedUnitFloat::clamped(1.0);
        state.facial.gaze_silence_ms = 0;
        tick_ocular_dynamics(&mut state, 16);
        let effective = resolve_effective_blendshapes(&state.expression, &state.facial);
        let wide = effective.get(ArkitBlendshape::EyeWideLeft).get();
        assert!(wide > 0.1);
        let (lx, rx) = clamp_vergence(-0.4, 0.4);
        assert!((rx - lx) <= 0.021);

        state.tracking_tuning.gaze_mode = vstrem_domain::GazeMode::Cursor;
        state.peripheral_rig.mouse_position = glam::Vec2::new(0.5, -0.5);
        tick_ocular_dynamics(&mut state, 16);
        let (yaw_l, pitch_l, _) = state.motion.left_eye_rotation.to_euler(glam::EulerRot::YXZ);
        let (yaw_r, pitch_r, _) = state
            .motion
            .right_eye_rotation
            .to_euler(glam::EulerRot::YXZ);
        assert!((yaw_l - 0.21).abs() < 1e-3 && (yaw_r - 0.21).abs() < 1e-3);
        assert!((pitch_l + 0.15).abs() < 1e-3 && (pitch_r + 0.15).abs() < 1e-3);
        state.peripheral_rig.mouse_position = glam::Vec2::new(-2.0, 2.0);
        tick_ocular_dynamics(&mut state, 16);
        let (yl2, pl2, _) = state.motion.left_eye_rotation.to_euler(glam::EulerRot::YXZ);
        let (yr2, pr2, _) = state
            .motion
            .right_eye_rotation
            .to_euler(glam::EulerRot::YXZ);
        assert!((yl2 + 0.42).abs() < 1e-3 && (yr2 + 0.42).abs() < 1e-3);
        assert!((pl2 - 0.30).abs() < 1e-3 && (pr2 - 0.30).abs() < 1e-3);
    }
}
