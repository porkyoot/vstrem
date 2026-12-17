//! Pure stage camera controller: spherical orbit, pan, zoom/FOV, aspect ratio, and 8 spring presets.

use glam::Vec3;
use vstrem_domain::{
    AspectRatioPreset, CameraPreset, CameraPresetSlot, CameraVelocity, FovDegrees, StageCameraState,
};

use super::physics::{Spring1D, SpringVec3};

const MIN_PITCH_RAD: f32 = -1.45;
const MAX_PITCH_RAD: f32 = 1.45;
const MIN_DISTANCE_M: f32 = 0.4;
const MAX_DISTANCE_M: f32 = 8.0;
const PAN_LIMIT_M: f32 = 5.0;
const CAMERA_STIFFNESS: f32 = 160.0;
const CAMERA_DAMPING: f32 = 1.0;
const SETTLE_EPSILON: f32 = 1.0 / 1024.0;

fn wrap_angle_rad(angle: f32) -> f32 {
    angle.sin().atan2(angle.cos())
}

fn cancel_transition(cam: &mut StageCameraState) {
    cam.transition_target = None;
    cam.velocity = CameraVelocity::default();
    cam.active_preset = None;
}

/// Orbits the stage camera spherically by `(delta_yaw, delta_pitch)` radians.
pub fn orbit(cam: &mut StageCameraState, delta_yaw: f32, delta_pitch: f32) {
    if !delta_yaw.is_finite() || !delta_pitch.is_finite() {
        return;
    }
    cam.yaw_rad = wrap_angle_rad(cam.yaw_rad + delta_yaw);
    cam.pitch_rad = (cam.pitch_rad + delta_pitch).clamp(MIN_PITCH_RAD, MAX_PITCH_RAD);
    cancel_transition(cam);
}

/// Pans the stage camera look-at target in local right/up meters.
pub fn pan(cam: &mut StageCameraState, delta_x: f32, delta_y: f32) {
    if !delta_x.is_finite() || !delta_y.is_finite() {
        return;
    }
    let right = Vec3::new(cam.yaw_rad.cos(), 0.0, -cam.yaw_rad.sin());
    let next = cam.target + right * delta_x + Vec3::Y * delta_y;
    cam.target = next.clamp(Vec3::splat(-PAN_LIMIT_M), Vec3::splat(PAN_LIMIT_M));
    cancel_transition(cam);
}

/// Zooms the stage camera by adding `delta_distance` meters within `[0.4, 8.0]`.
pub fn zoom(cam: &mut StageCameraState, delta_distance: f32) {
    if !delta_distance.is_finite() {
        return;
    }
    cam.distance = (cam.distance + delta_distance).clamp(MIN_DISTANCE_M, MAX_DISTANCE_M);
    cancel_transition(cam);
}

/// Sets the camera vertical FOV directly.
pub fn set_fov(cam: &mut StageCameraState, fov: FovDegrees) {
    cam.fov = fov;
    cancel_transition(cam);
}

/// Selects the active framing aspect ratio preset.
pub const fn set_aspect_ratio(cam: &mut StageCameraState, ratio: AspectRatioPreset) {
    cam.aspect_ratio = ratio;
}

/// Saves the current camera pose into one of the 8 preset slots.
pub const fn save_preset(cam: &mut StageCameraState, slot: CameraPresetSlot) {
    cam.presets[slot.index()] = Some(CameraPreset {
        yaw_rad: cam.yaw_rad,
        pitch_rad: cam.pitch_rad,
        distance: cam.distance,
        target: cam.target,
        fov: cam.fov,
    });
    cam.active_preset = Some(slot);
}

/// Recalls a saved camera preset slot (snapping immediately if `reduced_motion` is active).
pub fn select_preset(cam: &mut StageCameraState, slot: CameraPresetSlot, reduced_motion: bool) {
    let Some(preset) = cam.presets[slot.index()] else {
        return;
    };
    cam.active_preset = Some(slot);
    if reduced_motion {
        snap_to_preset(cam, preset);
    } else {
        cam.transition_target = Some(preset);
    }
}

fn snap_to_preset(cam: &mut StageCameraState, preset: CameraPreset) {
    cam.yaw_rad = wrap_angle_rad(preset.yaw_rad);
    cam.pitch_rad = preset.pitch_rad.clamp(MIN_PITCH_RAD, MAX_PITCH_RAD);
    cam.distance = preset.distance.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M);
    cam.target = preset
        .target
        .clamp(Vec3::splat(-PAN_LIMIT_M), Vec3::splat(PAN_LIMIT_M));
    cam.fov = preset.fov;
    cam.transition_target = None;
    cam.velocity = CameraVelocity::default();
}

/// Advances any active spring-animated camera preset transition by `dt_ms`.
pub fn tick(cam: &mut StageCameraState, dt_ms: f32, reduced_motion: bool) {
    let Some(goal) = cam.transition_target else {
        return;
    };
    if reduced_motion {
        snap_to_preset(cam, goal);
        return;
    }
    let yaw_target = cam.yaw_rad + wrap_angle_rad(goal.yaw_rad - cam.yaw_rad);
    let yaw = step_scalar(cam.yaw_rad, cam.velocity.yaw_rad_s, yaw_target, dt_ms);
    let pitch = step_scalar(
        cam.pitch_rad,
        cam.velocity.pitch_rad_s,
        goal.pitch_rad,
        dt_ms,
    );
    let dist = step_scalar(
        cam.distance,
        cam.velocity.distance_m_s,
        goal.distance,
        dt_ms,
    );
    let fov = step_scalar(cam.fov.get(), cam.velocity.fov_deg_s, goal.fov.get(), dt_ms);
    let focus = SpringVec3 {
        value: cam.target,
        velocity: cam.velocity.target_m_s,
        stiffness: CAMERA_STIFFNESS,
        damping_ratio: CAMERA_DAMPING,
    }
    .step(goal.target, dt_ms, false);

    cam.yaw_rad = wrap_angle_rad(yaw.value);
    cam.pitch_rad = pitch.value.clamp(MIN_PITCH_RAD, MAX_PITCH_RAD);
    cam.distance = dist.value.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M);
    cam.target = focus
        .value
        .clamp(Vec3::splat(-PAN_LIMIT_M), Vec3::splat(PAN_LIMIT_M));
    cam.fov = FovDegrees::new(fov.value.clamp(FovDegrees::MIN, FovDegrees::MAX))
        .unwrap_or(FovDegrees::DEFAULT);
    cam.velocity = CameraVelocity {
        yaw_rad_s: yaw.velocity,
        pitch_rad_s: pitch.velocity,
        distance_m_s: dist.velocity,
        target_m_s: focus.velocity,
        fov_deg_s: fov.velocity,
    };
    if is_settled(cam, goal) {
        snap_to_preset(cam, goal);
    }
}

fn step_scalar(value: f32, velocity: f32, target: f32, dt_ms: f32) -> Spring1D {
    let spring = Spring1D {
        value,
        velocity,
        stiffness: CAMERA_STIFFNESS,
        damping_ratio: CAMERA_DAMPING,
    };
    spring.step(target, dt_ms, false)
}

fn is_settled(cam: &StageCameraState, goal: CameraPreset) -> bool {
    let max_delta = wrap_angle_rad(goal.yaw_rad - cam.yaw_rad)
        .abs()
        .max((cam.pitch_rad - goal.pitch_rad).abs())
        .max((cam.distance - goal.distance).abs())
        .max(cam.target.distance(goal.target))
        .max((cam.fov.get() - goal.fov.get()).abs());
    max_delta < SETTLE_EPSILON
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use vstrem_domain::{CameraPreset, CameraPresetSlot, FovDegrees, StageCameraState};

    use super::{
        PAN_LIMIT_M, SETTLE_EPSILON, is_settled, orbit, save_preset, select_preset, snap_to_preset,
        tick, wrap_angle_rad,
    };

    #[test]
    fn presets_cancel_transition_snap_and_settle_exact_boundaries() {
        assert!((wrap_angle_rad(4.0) - (4.0 - core::f32::consts::TAU)).abs() < 1e-5);
        let mut cam = StageCameraState::default();
        orbit(&mut cam, 0.6, 0.3);
        save_preset(&mut cam, CameraPresetSlot::Slot2);
        orbit(&mut cam, -0.6, -0.3);
        select_preset(&mut cam, CameraPresetSlot::Slot2, false);
        tick(&mut cam, 16.0, false);
        assert!(cam.transition_target.is_some());
        orbit(&mut cam, 0.0, 0.0);
        assert!(cam.transition_target.is_none());
        select_preset(&mut cam, CameraPresetSlot::Slot2, false);
        for _ in 0..120 {
            tick(&mut cam, 16.0, false);
        }
        assert!(cam.transition_target.is_none());
        let goal = CameraPreset {
            yaw_rad: 0.25,
            pitch_rad: 0.25,
            distance: 1.6,
            target: Vec3::new(-9.0, 0.0, 0.0),
            fov: FovDegrees::DEFAULT,
        };
        snap_to_preset(&mut cam, goal);
        assert!((cam.target.x + PAN_LIMIT_M).abs() < 1e-5);
        let exact = CameraPreset {
            target: cam.target,
            ..goal
        };
        assert!(is_settled(&cam, exact));
        assert!(!is_settled(
            &cam,
            CameraPreset {
                yaw_rad: 0.25 + SETTLE_EPSILON,
                ..exact
            }
        ));
    }

    #[test]
    fn yaw_transition_takes_shortest_path_across_pi_boundary() {
        let mut cam = StageCameraState::default();
        orbit(&mut cam, -3.10, 0.0);
        save_preset(&mut cam, CameraPresetSlot::Slot1);

        let mut cam2 = StageCameraState::default();
        orbit(&mut cam2, 3.10, 0.0);
        cam2.presets = cam.presets;
        select_preset(&mut cam2, CameraPresetSlot::Slot1, false);

        for _ in 0..30 {
            tick(&mut cam2, 16.0, false);
            assert!(
                cam2.yaw_rad.abs() > 2.9,
                "yaw should cross +/-PI, not 0.0: {}",
                cam2.yaw_rad
            );
        }
    }
}
