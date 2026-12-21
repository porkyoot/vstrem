//! Pure deterministic state transition machine: `reduce(&AppState, AppEvent) -> (AppState, SmallVec<[AppEffect; 8]>)`.

use smallvec::SmallVec;
use vstrem_domain::{AppEffect, AppEvent, AppState, DeltaTime, TelemetryEvent};

use super::{
    avatar, camera, camera_framing, environment, expression, facial, lighting, motion, peripheral,
    pointer, props, stage_fx, studio, tracking_tuning,
};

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
                smallvec::smallvec![AppEffect::UploadGpuState, AppEffect::SubmitPipeWireFrame],
            )
        }
        AppEvent::LoadAvatarRequested(path) => {
            next.avatar_path = Some(path.clone());
            (next, smallvec::smallvec![avatar::request_load(path)])
        }
        AppEvent::AvatarLoaded { path, metadata } => {
            next.facial.capability = facial::classify_rig_capability(&metadata.available_morphs);
            avatar::apply_loaded(&mut next, path, metadata);
            (
                next,
                smallvec::smallvec![
                    AppEffect::EmitTelemetry(TelemetryEvent::AvatarLoaded),
                    AppEffect::UploadGpuState,
                    AppEffect::NotifyIpcStateChanged,
                ],
            )
        }
        AppEvent::AvatarLoadFailed => (next, smallvec::smallvec![avatar::load_failed_effect()]),
        AppEvent::SetReducedMotion(enabled) => {
            next.reduced_motion = enabled;
            (next, smallvec::smallvec![AppEffect::NotifyIpcStateChanged])
        }
        other => {
            apply_subsystem_event(&mut next, other);
            (
                next,
                smallvec::smallvec![AppEffect::UploadGpuState, AppEffect::NotifyIpcStateChanged],
            )
        }
    }
}

fn seconds_to_ms_u32(seconds: f32) -> u32 {
    vstrem_tokens::f32_to_u32_round_clamped(seconds.clamp(0.0, 60.0) * 1000.0, 60_000)
}

fn reduce_tick(state: &mut AppState, dt: DeltaTime) {
    let seconds = dt.seconds();
    let frame_ms = seconds * 1000.0;
    let elapsed_ms = seconds_to_ms_u32(seconds);

    camera::tick(&mut state.camera, frame_ms, state.reduced_motion);
    let smooth = state.tracking_tuning.kalman_smoothing;
    motion::tick_with_smoothing(&mut state.motion, seconds, state.reduced_motion, smooth);
    tracking_tuning::tick_transition_loop(state, seconds);
    let spring_cfg = expression::ExpressionSpringCfg {
        stiffness: state.tracking_tuning.transition_stiffness,
        damping_ratio: state.tracking_tuning.transition_damping,
        mixer_sensitivity: state.tracking_tuning.mixer_sensitivity,
        reduced_motion: state.reduced_motion,
    };
    expression::tick_with_spring(&mut state.expression, &mut state.rng, seconds, spring_cfg);
    facial::tick_ocular_dynamics(state, elapsed_ms);
    environment::tick(&mut state.wind, &mut state.rng, seconds);
    lighting::tick(&mut state.lighting, elapsed_ms, state.reduced_motion);
    let preset = &state.particle_preset;
    stage_fx::tick_with_preset(&mut state.stage_fx, preset, &mut state.rng, seconds);
    peripheral::tick(&mut state.peripheral_rig, seconds);
    pointer::tick(&mut state.pointer, elapsed_ms);
}

fn apply_subsystem_event(state: &mut AppState, event: AppEvent) {
    if !tracking_tuning::osc_channel_allows(state, &event) {
        return;
    }
    let Some(event) = route_camera_event(state, event) else {
        return;
    };
    let Some(event) = motion::apply_event(&mut state.motion, event) else {
        return;
    };
    let Some(event) = route_expression_event(state, event) else {
        return;
    };
    let Some(event) = facial::apply_event(state, event) else {
        return;
    };
    let Some(event) = route_ambiance_event(state, event) else {
        return;
    };
    let Some(event) = studio::apply_event(state, event) else {
        return;
    };
    let Some(event) = route_stage_event(state, event) else {
        return;
    };
    route_input_event(state, &event);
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
        AppEvent::SetAspectRatio(ratio) => {
            let bounds = state.avatar.as_ref().and_then(|a| a.bounds);
            camera_framing::set_aspect_ratio_with_bounds(&mut state.camera, ratio, bounds);
        }
        AppEvent::ToggleCameraProjection => camera::toggle_projection(&mut state.camera),
        AppEvent::ResetCamera => camera::reset(&mut state.camera, state.reduced_motion),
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

fn route_stage_event(state: &mut AppState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::UpsertProp(prop) => props::upsert_prop(&mut state.props, prop),
        AppEvent::ToggleProp { id, visible } => props::toggle_prop(&mut state.props, &id, visible),
        AppEvent::SpawnStageFx { kind, tint, ttl_ms } => {
            stage_fx::spawn(
                &mut state.stage_fx,
                &mut state.rng,
                stage_fx::StageFxSpawn { kind, tint, ttl_ms },
            );
        }
        AppEvent::ClearStageFx => stage_fx::clear(&mut state.stage_fx),
        other => return Some(other),
    }
    None
}

fn route_input_event(state: &mut AppState, event: &AppEvent) {
    match event {
        AppEvent::UpdatePeripheralRig(rig) => {
            peripheral::update_rig(&mut state.peripheral_rig, *rig);
        }
        AppEvent::SetPeripheralMode(mode) => {
            peripheral::set_mode_override(&mut state.peripheral_rig, *mode);
        }
        AppEvent::SetPointerMode(mode) => pointer::set_mode(&mut state.pointer, *mode),
        AppEvent::PointerInput {
            position_dp,
            pressed,
        } => pointer::apply_input(&mut state.pointer, *position_dp, *pressed),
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
        let orbit_pos = AppEvent::CameraOrbit {
            delta_yaw: 1.0,
            delta_pitch: 0.0,
        };
        let orbit_neg = AppEvent::CameraOrbit {
            delta_yaw: -1.0,
            delta_pitch: 0.0,
        };
        let slot1 = vstrem_domain::CameraPresetSlot::Slot1;
        let (s1, _) = reduce(&state, orbit_pos);
        let (s2, _) = reduce(&s1, AppEvent::SaveCameraPreset(slot1));
        let (s3, _) = reduce(&s2, orbit_neg);
        let (s4, _) = reduce(&s3, AppEvent::SelectCameraPreset(slot1));
        let (next, effects) = reduce(&s4, AppEvent::Tick(DeltaTime::new(0.1)?));
        assert_eq!(
            effects.as_slice(),
            &[AppEffect::UploadGpuState, AppEffect::SubmitPipeWireFrame]
        );
        assert!(next.camera.yaw_rad > 0.2 && next.camera.yaw_rad < 0.8);
        assert!(next.motion.breathing_phase_rad > 0.0);
        let (s5, _) = reduce(&next, AppEvent::ToggleCameraProjection);
        assert_eq!(
            s5.camera.projection,
            vstrem_domain::CameraProjection::Orthographic
        );
        let (s6, _) = reduce(&s5, AppEvent::ResetCamera);
        assert!(s6.camera.transition_target.is_some());
        Ok(())
    }
}
