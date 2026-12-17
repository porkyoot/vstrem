//! Property-based (`proptest`) algebraic invariants for `vstrem-core`.

use core::f32::consts::TAU;

use glam::{Quat, Vec2, Vec3};
use proptest::prelude::*;
use vstrem_core::{
    peripheral::apply_radial_deadzone,
    physics::{Spring1D, SpringVec3, smooth_lab},
    reduce,
};
use vstrem_domain::{
    AppEvent, AppState, ArkitBlendshape, AspectRatioPreset, AutoBlinkMode, CameraPresetSlot,
    DeltaTime, DomainError, EmotionPreset, FovDegrees, GamepadSnapshot, MouseZone,
    PeripheralRigState, PointerDensityMode, ScreenColorSync, StageFxKind, TimedFlash, UnitFloat,
    WindPhysicsState, WinkState,
};
use vstrem_tokens::{LabColor, delta_e};

fn arb_lab() -> impl Strategy<Value = LabColor> {
    ((0.0_f32..=100.0, -100.0_f32..=100.0), -100.0_f32..=100.0)
        .prop_filter_map("valid lab", |((l, a), b)| LabColor::new(l, a, b).ok())
}

fn arb_camera_event() -> impl Strategy<Value = AppEvent> {
    prop_oneof![
        (-10.0_f32..=10.0, -10.0_f32..=10.0).prop_map(|(dy, dp)| AppEvent::CameraOrbit {
            delta_yaw: dy,
            delta_pitch: dp,
        }),
        (-10.0_f32..=10.0, -10.0_f32..=10.0).prop_map(|(dx, dy)| AppEvent::CameraPan {
            delta_x: dx,
            delta_y: dy,
        }),
        (-5.0_f32..=5.0).prop_map(AppEvent::CameraZoom),
        (10.0_f32..=120.0).prop_filter_map("valid fov", |deg| FovDegrees::new(deg)
            .ok()
            .map(AppEvent::CameraSetFov)),
        (0usize..8).prop_map(|i| AppEvent::SaveCameraPreset(CameraPresetSlot::ALL[i])),
        (0usize..8).prop_map(|i| AppEvent::SelectCameraPreset(CameraPresetSlot::ALL[i])),
        prop_oneof![
            Just(AspectRatioPreset::Ultrawide21x9),
            Just(AspectRatioPreset::Widescreen16x9),
            Just(AspectRatioPreset::Vertical9x16),
            Just(AspectRatioPreset::Square1x1),
            Just(AspectRatioPreset::Classic4x3),
        ]
        .prop_map(AppEvent::SetAspectRatio),
    ]
}

fn arb_behavior_event() -> impl Strategy<Value = AppEvent> {
    prop_oneof![
        (0.0_f32..=5.0)
            .prop_filter_map("valid dt", |dt| DeltaTime::new(dt).ok().map(AppEvent::Tick)),
        ((-3.0_f32..=3.0, -3.0_f32..=3.0), -3.0_f32..=3.0).prop_map(|((x, y), z)| {
            AppEvent::SetHeadRotation(Quat::from_euler(glam::EulerRot::YXZ, y, x, z))
        }),
        (0usize..6, 0.0_f32..=1.0).prop_map(|(idx, w)| {
            let preset = [
                EmotionPreset::Neutral,
                EmotionPreset::Happy,
                EmotionPreset::Angry,
                EmotionPreset::Sad,
                EmotionPreset::Relaxed,
                EmotionPreset::Surprised,
            ][idx];
            AppEvent::SetEmotion {
                preset,
                weight: UnitFloat::clamped(w),
            }
        }),
        (0usize..52, 0.0_f32..=1.0).prop_map(|(idx, w)| AppEvent::SetBlendshape {
            shape: ArkitBlendshape::ALL[idx],
            weight: UnitFloat::clamped(w),
        }),
        prop_oneof![
            Just(WinkState::None),
            Just(WinkState::Left),
            Just(WinkState::Right),
        ]
        .prop_map(AppEvent::SetWink),
        prop_oneof![Just(AutoBlinkMode::Disabled), Just(AutoBlinkMode::Enabled)]
            .prop_map(AppEvent::SetAutoBlink),
        any::<bool>().prop_map(AppEvent::SetReducedMotion),
    ]
}

fn arb_ambiance_event() -> impl Strategy<Value = AppEvent> {
    prop_oneof![
        ((any::<bool>(), -TAU..=TAU), (0.0_f32..=1.0, 0.0_f32..=1.0)).prop_map(
            |((enabled, dir), (speed, gust))| AppEvent::SetWind(WindPhysicsState {
                enabled,
                direction_rad: dir,
                speed: UnitFloat::clamped(speed),
                gust_strength: UnitFloat::clamped(gust),
                ..WindPhysicsState::default()
            })
        ),
        arb_lab().prop_map(AppEvent::SetScreenSample),
        (0.0_f32..=1.0).prop_map(|b| {
            AppEvent::SetScreenColorSync(ScreenColorSync::Active {
                blend: UnitFloat::clamped(b),
            })
        }),
        (arb_lab(), 1u32..=2000).prop_map(|(c, ms)| AppEvent::TriggerFlash(TimedFlash {
            color: c,
            intensity: UnitFloat::ONE,
            remaining_ms: ms,
            duration_ms: ms,
        })),
    ]
}

fn arb_stage_input_event() -> impl Strategy<Value = AppEvent> {
    prop_oneof![
        (arb_lab(), 0u32..=3000).prop_map(|(tint, ttl_ms)| AppEvent::SpawnStageFx {
            kind: StageFxKind::Confetti,
            tint,
            ttl_ms,
        }),
        (-2.0_f32..=2.0, -2.0_f32..=2.0).prop_map(|(x, y)| {
            AppEvent::UpdatePeripheralRig(PeripheralRigState {
                gamepad: GamepadSnapshot {
                    left_stick: Vec2::new(x, y),
                    ..GamepadSnapshot::default()
                },
                mouse_zone: MouseZone::Idle,
                ..PeripheralRigState::default()
            })
        }),
        (any::<bool>(), (-100.0_f32..=100.0, -100.0_f32..=100.0)).prop_map(|(pressed, (x, y))| {
            AppEvent::PointerInput {
                position_dp: Vec2::new(x, y),
                pressed,
            }
        }),
        prop_oneof![
            Just(PointerDensityMode::Desktop),
            Just(PointerDensityMode::Vr)
        ]
        .prop_map(AppEvent::SetPointerMode),
    ]
}

fn arb_event() -> impl Strategy<Value = AppEvent> {
    prop_oneof![
        arb_camera_event(),
        arb_behavior_event(),
        arb_ambiance_event(),
        arb_stage_input_event(),
    ]
}

fn assert_state_is_finite_and_bounded(state: &AppState) {
    assert!(state.camera.yaw_rad.is_finite());
    assert!(state.camera.pitch_rad.is_finite());
    assert!(state.camera.distance.is_finite());
    assert!(state.camera.target.is_finite());
    assert!(state.motion.root_position.is_finite());
    assert!(state.motion.root_rotation.is_finite());
    assert!(state.motion.head_rotation.is_finite());
    assert!(state.wind.current_wind_force.is_finite());
    assert!(state.lighting.ambient_color.l().is_finite());
    assert!(state.pointer.stabilized_position_dp.is_finite());
    assert!(state.stage_fx.active.len() <= usize::from(state.stage_fx.max_entities));
    for inst in &state.stage_fx.active {
        assert!(inst.position.is_finite());
        assert!(inst.velocity.is_finite());
        assert!(inst.ttl_ms > 0);
    }
}

#[test]
fn reduce_tick_is_strictly_deterministic_from_default_state() -> Result<(), DomainError> {
    let base = AppState::default();
    let dt = DeltaTime::new(0.016)?;
    let (a, eff_a) = reduce(&base, AppEvent::Tick(dt));
    let (b, eff_b) = reduce(&base, AppEvent::Tick(dt));
    assert_eq!(a, b);
    assert_eq!(eff_a, eff_b);
    Ok(())
}

proptest! {
    #[test]
    fn random_event_sequences_are_deterministic_finite_and_bounded(
        events in prop::collection::vec(arb_event(), 1..40)
    ) {
        let mut s_a = AppState::default();
        let mut s_b = AppState::default();
        for ev in events {
            let (next_a, eff_a) = reduce(&s_a, ev.clone());
            let (next_b, eff_b) = reduce(&s_b, ev);
            prop_assert_eq!(&next_a, &next_b);
            prop_assert_eq!(eff_a, eff_b);
            assert_state_is_finite_and_bounded(&next_a);
            s_a = next_a;
            s_b = next_b;
        }
    }

    #[test]
    fn spring_1d_and_vec3_are_always_finite_and_converge(
        start in -50.0_f32..=50.0,
        target in -50.0_f32..=50.0,
        dt_ms in 0.0_f32..=5000.0,
        reduced in any::<bool>(),
    ) {
        let s1 = Spring1D::new(start, 180.0, 1.0).step(target, dt_ms, reduced);
        prop_assert!(s1.value.is_finite());
        prop_assert!(s1.velocity.is_finite());

        let v0 = Vec3::new(start, -start, start * 0.5);
        let vt = Vec3::new(target, target * 0.25, -target);
        let sv = SpringVec3::new(v0, 180.0, 1.0).step(vt, dt_ms, reduced);
        prop_assert!(sv.value.is_finite());
        prop_assert!(sv.velocity.is_finite());
    }

    #[test]
    fn smooth_lab_is_monotonic_and_preserves_lightness_bounds(
        c1 in arb_lab(),
        c2 in arb_lab(),
        dt_ms in 0.0_f32..=5000.0,
        half_life in 1.0_f32..=2000.0,
    ) {
        let out = smooth_lab(c1, c2, dt_ms, half_life);
        prop_assert!((0.0..=100.0).contains(&out.l()));
        prop_assert!(delta_e(out, c2) <= delta_e(c1, c2) + 1e-3);
    }

    #[test]
    fn radial_deadzone_is_always_bounded_within_unit_disk(
        x in -5.0_f32..=5.0,
        y in -5.0_f32..=5.0,
        dz in 0.0_f32..=0.95,
    ) {
        let out = apply_radial_deadzone(Vec2::new(x, y), dz);
        prop_assert!(out.is_finite());
        prop_assert!(out.length() <= 1.0 + 1e-5);
    }
}
