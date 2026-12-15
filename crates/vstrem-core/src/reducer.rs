//! Pure deterministic state transition machine: `reduce(&AppState, AppEvent) -> (AppState, SmallVec<[AppEffect; 8]>)`.

use smallvec::{SmallVec, smallvec};
use vstrem_domain::{AppEffect, AppEvent, AppState, DeltaTime, I18nKey};

use super::avatar;
use super::camera;
use super::environment;
use super::expression;
use super::lighting;
use super::motion;
use super::peripheral;
use super::pointer;
use super::props;
use super::stage_fx;
use super::stage_fx::StageFxSpawn;

/// Pure Haskell-style state transition for the `vstrem` Functional Core.
///
/// Zero I/O, zero `async`, zero system clock access. Identical `(state, event)`
/// inputs always yield bit-for-bit identical `(AppState, SmallVec<[AppEffect; 8]>)`.
#[must_use]
pub fn reduce(state: &AppState, event: AppEvent) -> (AppState, SmallVec<[AppEffect; 8]>) {
    let mut next = state.clone();
    match event {
        AppEvent::Tick(dt) => {
            reduce_tick(&mut next, dt);
            (
                next,
                smallvec![AppEffect::UploadGpuState, AppEffect::SubmitPipeWireFrame],
            )
        }
        AppEvent::LoadAvatarRequested(path) => (next, smallvec![avatar::request_load(path)]),
        AppEvent::AvatarLoaded { path, metadata } => {
            avatar::apply_loaded(&mut next, path, metadata);
            (
                next,
                smallvec![
                    AppEffect::EmitTelemetry {
                        key: I18nKey::StatusAvatarLoaded,
                    },
                    AppEffect::UploadGpuState,
                    AppEffect::NotifyIpcStateChanged,
                ],
            )
        }
        AppEvent::AvatarLoadFailed => (next, smallvec![avatar::load_failed_effect()]),
        AppEvent::SetReducedMotion(enabled) => {
            next.reduced_motion = enabled;
            (next, smallvec![AppEffect::NotifyIpcStateChanged])
        }
        other => {
            apply_subsystem_event(&mut next, other);
            (
                next,
                smallvec![AppEffect::UploadGpuState, AppEffect::NotifyIpcStateChanged],
            )
        }
    }
}

fn seconds_to_ms_u32(seconds: f32) -> u32 {
    let mut rem = (seconds.clamp(0.0, 60.0) * 1000.0).round();
    let mut result: u32 = 0;
    for shift in (0..16).rev() {
        let bit = 1_u16 << shift;
        let unit_ms = f32::from(bit);
        if rem >= unit_ms {
            rem -= unit_ms;
            result += u32::from(bit);
        }
    }
    result
}

fn reduce_tick(state: &mut AppState, dt: DeltaTime) {
    let seconds = dt.seconds();
    let frame_ms = seconds * 1000.0;
    let elapsed_ms = seconds_to_ms_u32(seconds);

    camera::tick(&mut state.camera, frame_ms, state.reduced_motion);
    motion::tick(&mut state.motion, seconds, state.reduced_motion);
    expression::tick(
        &mut state.expression,
        &mut state.rng,
        seconds,
        state.reduced_motion,
    );
    environment::tick(&mut state.wind, &mut state.rng, seconds);
    lighting::tick(&mut state.lighting, elapsed_ms, state.reduced_motion);
    stage_fx::tick(&mut state.stage_fx, seconds, elapsed_ms);
    peripheral::tick(&mut state.peripheral_rig, seconds);
    pointer::tick(&mut state.pointer, elapsed_ms);
}

fn apply_subsystem_event(state: &mut AppState, event: AppEvent) {
    let Some(event) = route_camera_event(state, event) else {
        return;
    };
    let Some(event) = route_motion_event(state, event) else {
        return;
    };
    let Some(event) = route_expression_event(state, event) else {
        return;
    };
    let Some(event) = route_ambiance_event(state, event) else {
        return;
    };
    route_stage_and_input_event(state, event);
}

fn route_camera_event(state: &mut AppState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::CameraOrbit {
            delta_yaw,
            delta_pitch,
        } => camera::orbit(&mut state.camera, delta_yaw, delta_pitch),
        AppEvent::CameraPan { delta_x, delta_y } => {
            camera::pan(&mut state.camera, delta_x, delta_y);
        }
        AppEvent::CameraZoom(delta) => camera::zoom(&mut state.camera, delta),
        AppEvent::CameraSetFov(fov) => camera::set_fov(&mut state.camera, fov),
        AppEvent::SelectCameraPreset(slot) => {
            camera::select_preset(&mut state.camera, slot, state.reduced_motion);
        }
        AppEvent::SaveCameraPreset(slot) => camera::save_preset(&mut state.camera, slot),
        AppEvent::SetAspectRatio(ratio) => camera::set_aspect_ratio(&mut state.camera, ratio),
        other => return Some(other),
    }
    None
}

fn route_motion_event(state: &mut AppState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::SetHeadRotation(rot) => motion::set_head_rotation(&mut state.motion, rot),
        AppEvent::SetRootPose { position, rotation } => {
            motion::set_root_pose(&mut state.motion, position, rotation);
        }
        AppEvent::SetOscStatus(status) => motion::set_osc_status(&mut state.motion, status),
        AppEvent::SetBreathing { rate_hz, amplitude } => {
            motion::set_breathing(&mut state.motion, rate_hz, amplitude);
        }
        AppEvent::RecalibratePose => motion::recalibrate(&mut state.motion),
        other => return Some(other),
    }
    None
}

fn route_expression_event(state: &mut AppState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::SetEmotion { preset, weight } => {
            expression::set_emotion(&mut state.expression, preset, weight);
        }
        AppEvent::SetBlendshape { shape, weight } => {
            expression::set_blendshape(&mut state.expression, shape, weight);
        }
        AppEvent::SetWink(wink) => expression::set_wink(&mut state.expression, wink),
        AppEvent::SetAutoBlink(mode) => expression::set_auto_blink(&mut state.expression, mode),
        other => return Some(other),
    }
    None
}

fn route_ambiance_event(state: &mut AppState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::SetWind(wind) => environment::set_wind(&mut state.wind, wind),
        AppEvent::SetAmbientLight(color) => lighting::set_ambient_light(&mut state.lighting, color),
        AppEvent::SetScreenSample(sample) => {
            lighting::set_screen_sample(&mut state.lighting, sample);
        }
        AppEvent::SetScreenColorSync(sync) => lighting::set_screen_sync(&mut state.lighting, sync),
        AppEvent::TriggerFlash(flash) => lighting::trigger_flash(&mut state.lighting, flash),
        other => return Some(other),
    }
    None
}

fn route_stage_and_input_event(state: &mut AppState, event: AppEvent) {
    match event {
        AppEvent::UpsertProp(prop) => props::upsert_prop(&mut state.props, prop),
        AppEvent::ToggleProp { id, visible } => props::toggle_prop(&mut state.props, &id, visible),
        AppEvent::SpawnStageFx { kind, tint, ttl_ms } => {
            stage_fx::spawn(
                &mut state.stage_fx,
                &mut state.rng,
                StageFxSpawn { kind, tint, ttl_ms },
            );
        }
        AppEvent::ClearStageFx => stage_fx::clear(&mut state.stage_fx),
        AppEvent::UpdatePeripheralRig(rig) => {
            peripheral::update_rig(&mut state.peripheral_rig, rig);
        }
        AppEvent::SetPeripheralMode(mode) => {
            peripheral::set_mode_override(&mut state.peripheral_rig, mode);
        }
        AppEvent::SetPointerMode(mode) => pointer::set_mode(&mut state.pointer, mode),
        AppEvent::PointerInput {
            position_dp,
            pressed,
        } => pointer::apply_input(&mut state.pointer, position_dp, pressed),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppEffect, AppEvent, AppState, DeltaTime, DomainError};

    use super::{reduce, seconds_to_ms_u32};

    #[test]
    fn seconds_to_ms_u32_and_reduce_routing_cover_all_events() -> Result<(), DomainError> {
        assert_eq!(seconds_to_ms_u32(0.0), 0);
        assert_eq!(seconds_to_ms_u32(0.016), 16);
        assert_eq!(seconds_to_ms_u32(1.25), 1250);
        assert_eq!(seconds_to_ms_u32(100.0), 60_000);

        let state = AppState::default();
        let (s1, _) = reduce(
            &state,
            AppEvent::CameraOrbit {
                delta_yaw: 1.0,
                delta_pitch: 0.0,
            },
        );
        let (s2, _) = reduce(
            &s1,
            AppEvent::SaveCameraPreset(vstrem_domain::CameraPresetSlot::Slot1),
        );
        let (s3, _) = reduce(
            &s2,
            AppEvent::CameraOrbit {
                delta_yaw: -1.0,
                delta_pitch: 0.0,
            },
        );
        let (s4, _) = reduce(
            &s3,
            AppEvent::SelectCameraPreset(vstrem_domain::CameraPresetSlot::Slot1),
        );
        let (next, effects) = reduce(&s4, AppEvent::Tick(DeltaTime::new(0.1)?));
        assert_eq!(
            effects.as_slice(),
            &[AppEffect::UploadGpuState, AppEffect::SubmitPipeWireFrame]
        );
        assert!(next.camera.yaw_rad > 0.2 && next.camera.yaw_rad < 0.8);
        assert!(next.motion.breathing_phase_rad > 0.0);
        Ok(())
    }
}
