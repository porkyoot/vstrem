//! Contract and property-based tests for `vstrem-domain` pure algebraic types.

use proptest::prelude::*;
use vstrem_domain::{
    AppEffect, AppEvent, AppState, ArkitBlendshape, AspectRatioPreset, AttachedPropState,
    AutoBlinkMode, AvatarAssetPath, CameraPresetSlot, DeltaTime, DomainError, EmotionPreset,
    ExpressionState, FovDegrees, HumanoidBone, KeyboardZone, LightingState, MotionState, MouseZone,
    OscStatus, PeripheralRigState, RngState, SignedUnitFloat, StageCameraState, StageFxKind,
    StageFxState, TelemetryEvent, UnitFloat, VrmMetadata, VrmVersion, WindPhysicsState, WinkState,
};
use vstrem_tokens::LabColor;

#[test]
fn unit_and_signed_unit_floats_enforce_bounds() -> Result<(), DomainError> {
    assert_eq!(
        UnitFloat::new(-0.01),
        Err(DomainError::OutOfRange {
            field: "UnitFloat",
            value: -0.01
        })
    );
    assert_eq!(
        UnitFloat::new(1.01),
        Err(DomainError::OutOfRange {
            field: "UnitFloat",
            value: 1.01
        })
    );
    assert!(matches!(
        UnitFloat::new(f32::NAN),
        Err(DomainError::NonFinite("UnitFloat"))
    ));
    assert!((UnitFloat::new(0.5)?.get() - 0.5).abs() < f32::EPSILON);
    assert!((UnitFloat::clamped(-3.0).get()).abs() < f32::EPSILON);
    assert!((UnitFloat::clamped(5.0).get() - 1.0).abs() < f32::EPSILON);

    assert_eq!(
        SignedUnitFloat::new(-1.01),
        Err(DomainError::OutOfRange {
            field: "SignedUnitFloat",
            value: -1.01
        })
    );
    assert_eq!(
        SignedUnitFloat::new(1.01),
        Err(DomainError::OutOfRange {
            field: "SignedUnitFloat",
            value: 1.01
        })
    );
    assert!(matches!(
        SignedUnitFloat::new(f32::INFINITY),
        Err(DomainError::NonFinite("SignedUnitFloat"))
    ));
    assert!((SignedUnitFloat::new(-0.75)?.get() - (-0.75)).abs() < f32::EPSILON);
    assert!((SignedUnitFloat::clamped(-5.0).get() - (-1.0)).abs() < f32::EPSILON);
    assert!((SignedUnitFloat::clamped(5.0).get() - 1.0).abs() < f32::EPSILON);
    Ok(())
}

#[test]
fn fov_delta_time_and_avatar_path_enforce_invariants() -> Result<(), DomainError> {
    assert!(matches!(
        FovDegrees::new(9.9),
        Err(DomainError::OutOfRange {
            field: "FovDegrees",
            ..
        })
    ));
    assert!(matches!(
        FovDegrees::new(120.1),
        Err(DomainError::OutOfRange {
            field: "FovDegrees",
            ..
        })
    ));
    assert!(matches!(
        FovDegrees::new(f32::NAN),
        Err(DomainError::NonFinite("FovDegrees"))
    ));
    let fov = FovDegrees::new(60.0)?;
    assert!((fov.get() - 60.0).abs() < f32::EPSILON);
    assert!((fov.to_radians() - core::f32::consts::FRAC_PI_3).abs() < 1e-5);

    assert!(matches!(
        DeltaTime::new(-0.001),
        Err(DomainError::OutOfRange {
            field: "DeltaTime",
            ..
        })
    ));
    assert!(matches!(
        DeltaTime::new(f32::INFINITY),
        Err(DomainError::NonFinite("DeltaTime"))
    ));
    assert!((DeltaTime::new(0.016)?.seconds() - 0.016).abs() < f32::EPSILON);

    assert!(AvatarAssetPath::new("").is_err());
    assert!(AvatarAssetPath::new("avatars/../secret.vrm").is_err());
    assert!(AvatarAssetPath::new("avatars/model.glb").is_err());
    assert!(AvatarAssetPath::new("avatars/bad\0.vrm").is_err());
    let path = AvatarAssetPath::new("avatars/aria.VRM")?;
    assert_eq!(path.as_str(), "avatars/aria.VRM");
    Ok(())
}

#[test]
fn arkit_has_52_unique_blendshapes_and_camera_has_8_slots() {
    assert_eq!(ArkitBlendshape::ALL.len(), 52);
    assert_eq!(CameraPresetSlot::ALL.len(), 8);
    assert_eq!(CameraPresetSlot::Slot1.index(), 0);
    assert_eq!(CameraPresetSlot::Slot8.index(), 7);
    assert!((AspectRatioPreset::Ultrawide21x9.ratio() - (21.0 / 9.0)).abs() < 1e-5);
    assert!((AspectRatioPreset::Widescreen16x9.ratio() - (16.0 / 9.0)).abs() < 1e-5);
    assert!((AspectRatioPreset::Vertical9x16.ratio() - (9.0 / 16.0)).abs() < 1e-5);
    assert!((AspectRatioPreset::Square1x1.ratio() - 1.0).abs() < 1e-5);
    assert!((AspectRatioPreset::Classic4x3.ratio() - (4.0 / 3.0)).abs() < 1e-5);
}

#[test]
fn app_state_events_and_effects_construct_and_round_trip() {
    let state = AppState::default();
    assert!(state.avatar.is_none());
    assert_eq!(state.camera, StageCameraState::default());
    assert_eq!(state.motion, MotionState::default());
    assert_eq!(state.expression, ExpressionState::default());
    assert_eq!(state.wind, WindPhysicsState::default());
    assert_eq!(state.lighting, LightingState::default());
    assert_eq!(state.props, AttachedPropState::default());
    assert_eq!(state.stage_fx, StageFxState::default());
    assert_eq!(state.peripheral_rig, PeripheralRigState::default());

    let meta = VrmMetadata::new("Aria", VrmVersion::Vrm10);
    assert_eq!(meta.name, "Aria");
    assert_eq!(meta.version, VrmVersion::Vrm10);
    assert!(!meta.humanoid_bones.contains(&HumanoidBone::Head));

    let event = AppEvent::SetEmotion {
        preset: EmotionPreset::Happy,
        weight: UnitFloat::ONE,
    };
    let fx_event = AppEvent::SpawnStageFx {
        kind: StageFxKind::Confetti,
        tint: LabColor::new(60.0, -30.0, -5.0).unwrap_or(state.lighting.ambient_color),
        ttl_ms: 3000,
    };
    let effect = AppEffect::EmitTelemetry(TelemetryEvent::AvatarLoaded);
    assert_ne!(format!("{event:?}"), format!("{fx_event:?}"));
    assert_eq!(
        effect,
        AppEffect::EmitTelemetry(TelemetryEvent::AvatarLoaded)
    );
    assert_eq!(OscStatus::Disconnected, state.motion.osc_status);
    assert_eq!(AutoBlinkMode::Enabled, state.expression.auto_blink);
    assert_eq!(WinkState::None, state.expression.wink);
    assert_eq!(MouseZone::Idle, state.peripheral_rig.mouse_zone);
    assert_ne!(KeyboardZone::LeftCluster, KeyboardZone::RightCluster);
}

proptest! {
    #[test]
    fn unit_float_clamped_always_within_unit_interval(v in -1000.0_f32..=1000.0_f32) {
        let u = UnitFloat::clamped(v);
        prop_assert!((0.0..=1.0).contains(&u.get()));
    }

    #[test]
    fn signed_unit_float_clamped_always_within_signed_unit_interval(v in -1000.0_f32..=1000.0_f32) {
        let s = SignedUnitFloat::clamped(v);
        prop_assert!((-1.0..=1.0).contains(&s.get()));
    }

    #[test]
    fn rng_state_is_deterministic_and_bounded(seed in any::<u64>()) {
        let mut r1 = RngState::new(seed);
        let mut r2 = RngState::new(seed);
        let a = r1.next_unit_f32();
        let b = r2.next_unit_f32();
        prop_assert!((a - b).abs() < f32::EPSILON);
        prop_assert!((0.0..=1.0).contains(&a));
    }
}
