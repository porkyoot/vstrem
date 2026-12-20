//! End-to-end deterministic reducer tests covering every `AppEvent` and `AppEffect`.

use glam::{Quat, Vec2, Vec3};
use vstrem_core::{
    environment::spring_multipliers, facial::resolve_effective_blendshapes,
    lighting::effective_ambient, motion::breathing_wave, reduce,
};
use vstrem_domain::{
    AppEffect, AppEvent, AppState, ArkitBlendshape, AspectRatioPreset, AttachedProp, AutoBlinkMode,
    AvatarAssetPath, CameraPresetSlot, DeltaTime, DomainError, EmotionPreset, FovDegrees,
    GamepadSnapshot, KeyboardZone, MouseZone, OscStatus, PeripheralMode, PeripheralRigState,
    PointerDensityMode, PointerPressPhase, PropSlot, ScreenColorSync, StageFxKind, TelemetryEvent,
    TimedFlash, UnitFloat, VrmMetadata, VrmVersion, WindPhysicsState, WinkState,
};
use vstrem_tokens::LabColor;

#[test]
fn reduce_handles_avatar_lifecycle_and_reduced_motion() -> Result<(), DomainError> {
    let state = AppState::default();
    let path = AvatarAssetPath::new("avatars/aria.vrm")?;

    let (s1, eff1) = reduce(&state, AppEvent::LoadAvatarRequested(path.clone()));
    assert_eq!(eff1.as_slice(), &[AppEffect::LoadVrmFromDisk(path.clone())]);
    assert!(s1.avatar.is_none());

    let mut meta = VrmMetadata::new("Aria", VrmVersion::Vrm10);
    meta.available_morphs.insert("JawOpen".to_owned());
    let (s2, eff2) = reduce(
        &s1,
        AppEvent::AvatarLoaded {
            path: path.clone(),
            metadata: meta,
        },
    );
    assert_eq!(s2.avatar_path, Some(path));
    assert!(
        s2.expression
            .available_morph_mask
            .contains(ArkitBlendshape::JawOpen)
    );
    assert!(eff2.contains(&AppEffect::EmitTelemetry(TelemetryEvent::AvatarLoaded)));

    let (s3, eff3) = reduce(&s2, AppEvent::AvatarLoadFailed);
    assert_eq!(
        eff3.as_slice(),
        &[AppEffect::EmitTelemetry(TelemetryEvent::AvatarLoadFailed)]
    );
    assert!(s3.avatar.is_some());

    let (s4, eff4) = reduce(&s3, AppEvent::SetReducedMotion(true));
    assert!(s4.reduced_motion);
    assert_eq!(eff4.as_slice(), &[AppEffect::NotifyIpcStateChanged]);
    Ok(())
}

#[test]
fn reduce_dispatches_camera_events() -> Result<(), DomainError> {
    let s0 = AppState::default();
    let (s1, _) = reduce(
        &s0,
        AppEvent::CameraOrbit {
            delta_yaw: 0.4,
            delta_pitch: 0.2,
        },
    );
    let (s2, _) = reduce(
        &s1,
        AppEvent::CameraPan {
            delta_x: 0.2,
            delta_y: -0.1,
        },
    );
    let (s3, _) = reduce(&s2, AppEvent::CameraZoom(0.5));
    let (s4, _) = reduce(&s3, AppEvent::CameraSetFov(FovDegrees::new(50.0)?));
    let (s5, _) = reduce(&s4, AppEvent::SetAspectRatio(AspectRatioPreset::Square1x1));
    let (s6, _) = reduce(&s5, AppEvent::SaveCameraPreset(CameraPresetSlot::Slot1));
    let (s7, _) = reduce(&s6, AppEvent::CameraZoom(-0.5));
    let (s8, _) = reduce(&s7, AppEvent::SelectCameraPreset(CameraPresetSlot::Slot1));
    assert!(s8.camera.transition_target.is_some());
    assert_eq!(s8.camera.aspect_ratio, AspectRatioPreset::Square1x1);
    Ok(())
}

#[test]
fn reduce_dispatches_motion_and_expression_events() -> Result<(), DomainError> {
    let s0 = AppState::default();
    let (s1, _) = reduce(
        &s0,
        AppEvent::SetOscStatus(OscStatus::Receiving { port: 9000 }),
    );
    let (s2, _) = reduce(&s1, AppEvent::SetHeadRotation(Quat::from_rotation_y(0.5)));
    let (s3, _) = reduce(
        &s2,
        AppEvent::SetRootPose {
            position: Vec3::new(0.1, 0.2, 0.3),
            rotation: Quat::from_rotation_x(0.2),
        },
    );
    let (s4, _) = reduce(
        &s3,
        AppEvent::SetEmotion {
            preset: EmotionPreset::Surprised,
            weight: UnitFloat::ONE,
        },
    );
    let (s5, _) = reduce(
        &s4,
        AppEvent::SetBlendshape {
            shape: ArkitBlendshape::CheekPuff,
            weight: UnitFloat::clamped(0.5),
        },
    );
    let (s6, _) = reduce(&s5, AppEvent::SetWink(WinkState::Left));
    let (s7, _) = reduce(&s6, AppEvent::SetAutoBlink(AutoBlinkMode::Disabled));
    let (s8, eff) = reduce(&s7, AppEvent::Tick(DeltaTime::new(0.1)?));

    assert_eq!(
        eff.as_slice(),
        &[AppEffect::UploadGpuState, AppEffect::SubmitPipeWireFrame]
    );
    assert_eq!(s8.motion.osc_status, OscStatus::Receiving { port: 9000 });
    assert!(breathing_wave(&s8.motion) > 0.0);
    let eff_shapes = resolve_effective_blendshapes(&s8.expression, &s8.facial);
    assert_eq!(
        eff_shapes.get(ArkitBlendshape::EyeBlinkLeft),
        UnitFloat::ONE
    );
    Ok(())
}

#[test]
fn reduce_dispatches_wind_and_lighting() -> Result<(), DomainError> {
    let s0 = AppState::default();
    let tint = LabColor::new(60.0, -25.0, 20.0).unwrap_or(s0.lighting.ambient_color);
    let (s1, _) = reduce(
        &s0,
        AppEvent::SetWind(WindPhysicsState {
            enabled: true,
            direction_rad: 0.5,
            speed: UnitFloat::clamped(0.6),
            gust_strength: UnitFloat::clamped(0.3),
            ..WindPhysicsState::default()
        }),
    );
    let (s2, _) = reduce(&s1, AppEvent::SetAmbientLight(tint));
    let (s3, _) = reduce(&s2, AppEvent::SetScreenSample(tint));
    let (s4, _) = reduce(
        &s3,
        AppEvent::SetScreenColorSync(ScreenColorSync::Active {
            blend: UnitFloat::ONE,
        }),
    );
    let (s5, _) = reduce(
        &s4,
        AppEvent::TriggerFlash(TimedFlash {
            color: tint,
            intensity: UnitFloat::ONE,
            remaining_ms: 200,
            duration_ms: 200,
        }),
    );
    assert!((effective_ambient(&s5.lighting).l() - 60.0).abs() < 1e-3);
    let (s6, _) = reduce(&s5, AppEvent::Tick(DeltaTime::new(0.65)?));
    assert!(s6.wind.current_wind_force.length() > 1.0);
    assert_eq!(spring_multipliers(&s6.wind), (1.0, 1.0));
    assert_eq!(s6.lighting.active_flashes.len(), 0);
    Ok(())
}

#[test]
fn reduce_dispatches_props_and_fx() -> Result<(), DomainError> {
    let s0 = AppState::default();
    let tint = LabColor::new(60.0, -25.0, 20.0).unwrap_or(s0.lighting.ambient_color);
    let (s1, _) = reduce(
        &s0,
        AppEvent::UpsertProp(AttachedProp {
            id: "glasses".to_owned(),
            slot: PropSlot::Head,
            local_offset: Vec3::ZERO,
            local_rotation: Quat::IDENTITY,
            scale: 1.0,
            visible: true,
        }),
    );
    assert!(s1.props.props.get("glasses").is_some_and(|p| p.visible));
    let (s2, _) = reduce(
        &s1,
        AppEvent::ToggleProp {
            id: "glasses".to_owned(),
            visible: false,
        },
    );
    let (s3, _) = reduce(
        &s2,
        AppEvent::SpawnStageFx {
            kind: StageFxKind::Confetti,
            tint,
            ttl_ms: 500,
        },
    );
    assert_eq!(s3.stage_fx.active.len(), 1);
    let (s4, _) = reduce(&s3, AppEvent::Tick(DeltaTime::new(0.65)?));
    assert!(!s4.props.props.get("glasses").is_some_and(|p| p.visible));
    assert_eq!(s4.stage_fx.active.len(), 0);
    Ok(())
}

#[test]
fn reduce_dispatches_rig_and_pointer_events() -> Result<(), DomainError> {
    let s0 = AppState::default();
    let (s1, _) = reduce(
        &s0,
        AppEvent::UpdatePeripheralRig(PeripheralRigState {
            gamepad: GamepadSnapshot {
                left_stick: Vec2::new(0.9, 0.0),
                ..GamepadSnapshot::default()
            },
            active_keyboard_zone: Some(KeyboardZone::CenterCluster),
            mouse_zone: MouseZone::Moving,
            ..PeripheralRigState::default()
        }),
    );
    let (s2, _) = reduce(&s1, AppEvent::SetPointerMode(PointerDensityMode::Vr));
    let (s3, _) = reduce(
        &s2,
        AppEvent::PointerInput {
            position_dp: Vec2::new(20.0, 0.0),
            pressed: true,
        },
    );
    let (s4, _) = reduce(&s3, AppEvent::Tick(DeltaTime::new(0.65)?));
    assert_eq!(s4.peripheral_rig.mode, PeripheralMode::Gamepad);
    assert_eq!(s4.pointer.press_phase, PointerPressPhase::LongPressed);
    assert!((s4.pointer.stabilized_position_dp.x - 12.0).abs() < 1e-4);
    Ok(())
}
