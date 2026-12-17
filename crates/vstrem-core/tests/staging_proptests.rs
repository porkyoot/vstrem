//! Algebraic property-based tests for Safe-Stream Staging (`BroadcastStore`) and studio invariants.

use proptest::prelude::*;
use vstrem_core::{BroadcastStore, StageDiff, dispatch_event};
use vstrem_domain::{
    AppEvent, AppState, DeltaTime, EmotionPreset, GhostThreshold, HumanoidBone, LightingState,
    MToonShaderParams, ShaderPipelineMode, SignedUnitFloat, SphericalDirection, StagingAction,
    StudioRoute, SymmetricBoneOffset, ThresholdComparator, UnitFloat, WindPhysicsState,
};

proptest! {
    #[test]
    fn non_live_routes_never_mutate_live_and_discard_restores_zero_diff(
        route_idx in 1_usize..StudioRoute::ALL.len(),
        speed in 0.0_f32..=1.0_f32,
        gust in 0.0_f32..=1.0_f32,
    ) {
        let route = StudioRoute::ALL[route_idx];
        prop_assert!(!route.is_direct_live());
        prop_assert!(route.shows_live_pip());

        let initial = WindPhysicsState::default();
        let mut store = BroadcastStore::new(initial);
        store.navigate(route);

        let fx = store.apply_edit(|w| {
            w.speed = UnitFloat::clamped(speed);
            w.gust_strength = UnitFloat::clamped(gust);
        });
        prop_assert!(fx.is_empty());
        prop_assert_eq!(store.live(), &initial);

        let discard_fx = store.apply_staging(StagingAction::DiscardDraft);
        prop_assert!(discard_fx.is_empty());
        prop_assert_eq!(store.staged(), store.live());
        prop_assert_eq!(store.staged_diff_count(), 0);
    }

    #[test]
    fn commit_to_live_always_synchronizes_live_and_staged(
        toony in 0.0_f32..=1.0_f32,
        shift in -1.0_f32..=1.0_f32,
        emissive in 0.0_f32..=4.0_f32,
        use_unlit in any::<bool>(),
    ) {
        let mut store = BroadcastStore::new(MToonShaderParams::default());
        store.navigate(StudioRoute::ALL[10]);

        let _ = store.apply_edit(|m| {
            m.shade_toony = UnitFloat::clamped(toony);
            m.shade_shift = SignedUnitFloat::clamped(shift);
            m.emissive_multiplier = emissive;
            m.pipeline = if use_unlit {
                ShaderPipelineMode::Unlit
            } else {
                ShaderPipelineMode::LilToonStyle
            };
        });

        let expected = *store.staged();
        let diff_before = store.staged_diff_count();
        let commit_fx = store.apply_staging(StagingAction::CommitToLive);
        prop_assert_eq!(commit_fx.is_empty(), diff_before == 0);
        prop_assert_eq!(store.live(), &expected);
        prop_assert_eq!(store.staged(), &expected);
        prop_assert_eq!(store.staged_diff_count(), 0);
    }

    #[test]
    fn spherical_direction_always_yields_unit_vector(
        az in prop::num::f32::ANY,
        el in prop::num::f32::ANY,
    ) {
        let dir = SphericalDirection::new(az, el);
        let v = dir.to_unit_vec3();
        prop_assert!(v.is_finite());
        prop_assert!((v.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn app_state_stage_diff_reflexivity_symmetry_and_exact_cancellation(
        route_idx in 1_usize..StudioRoute::ALL.len(),
        osc_port in 1024_u16..65535_u16,
        emissive in 0.0_f32..=3.0_f32,
        threshold in 0.0_f32..=1.0_f32,
        tick_s in 0.005_f32..0.05_f32,
    ) {
        let mut store = BroadcastStore::new(AppState::default());
        store.navigate(StudioRoute::ALL[route_idx]);
        let Ok(dt) = DeltaTime::new(tick_s) else {
            return Err(proptest::test_runner::TestCaseError::fail("invalid dt"));
        };

        // Tick must not create spurious staged diffs.
        let _ = dispatch_event(&mut store, AppEvent::Tick(dt));
        prop_assert_eq!(store.live().diff_count(store.live()), 0);
        prop_assert_eq!(store.staged_diff_count(), 0);

        // Staged edits to system + studio params produce symmetric diff_count > 0.
        let _ = store.apply_edit(|s| {
            s.system.osc_in_port = osc_port;
            s.mtoon.emissive_multiplier = emissive + 0.5;
            s.bone_offsets.insert(
                HumanoidBone::LeftUpperArm,
                SymmetricBoneOffset {
                    bone: HumanoidBone::LeftUpperArm,
                    euler_offset_rad: glam::Vec3::new(0.1, 0.2, 0.3),
                    mirror_symmetry: true,
                },
            );
            s.expression_thresholds.insert(
                EmotionPreset::Happy,
                GhostThreshold {
                    comparator: ThresholdComparator::GreaterOrEqual,
                    threshold: UnitFloat::clamped(threshold),
                    disable_blink_while_active: true,
                },
            );
        });
        let ab = store.live().diff_count(store.staged());
        let ba = store.staged().diff_count(store.live());
        prop_assert_eq!(ab, ba);
        prop_assert!(ab >= 3);

        // DiscardDraft cancels diff_count to 0.
        let _ = store.apply_staging(StagingAction::DiscardDraft);
        prop_assert_eq!(store.staged_diff_count(), 0);

        // Re-edit and CommitToLive cancels diff_count to 0.
        let _ = store.apply_edit(|s| s.mtoon.emissive_multiplier = emissive + 0.5);
        let _ = store.apply_staging(StagingAction::CommitToLive);
        prop_assert_eq!(store.staged_diff_count(), 0);
    }
}

#[test]
fn stage_diff_is_symmetric_and_reflexive_on_app_and_lighting() {
    let a = AppState::default();
    let mut b = a.clone();
    b.reduced_motion = !a.reduced_motion;
    b.wind.enabled = true;
    b.lighting.ambient_intensity = UnitFloat::ONE;

    assert_eq!(a.diff_count(&a), 0);
    assert_eq!(a.diff_count(&b), b.diff_count(&a));
    assert_eq!(a.diff_count(&b), 3);

    let l1 = LightingState::default();
    let mut l2 = l1.clone();
    l2.key_light.intensity = UnitFloat::ZERO;
    l2.rim_light.intensity = UnitFloat::ZERO;
    assert_eq!(l1.diff_count(&l2), l2.diff_count(&l1));
    assert_eq!(l1.diff_count(&l2), 2);
}

#[test]
fn broadcast_store_partial_eq_checks_live_staged_and_shell() {
    let s_a = BroadcastStore::new(WindPhysicsState::default());
    let mut s_b = s_a.clone();
    assert_eq!(s_a, s_b);
    s_b.navigate(StudioRoute::SystemTelemetryTui);
    assert_ne!(s_a, s_b);
    let mut s_c = s_a.clone();
    assert!(!s_c.apply_edit(|w| w.enabled = true).is_empty());
    assert_ne!(s_a, s_c);
    let mut s_d = s_a.clone();
    s_d.navigate(StudioRoute::SystemTelemetryTui);
    assert!(s_d.apply_edit(|w| w.enabled = true).is_empty());
    s_d.navigate(StudioRoute::default());
    assert_ne!(s_a, s_d);
}

#[test]
fn stage_diff_detects_every_camera_motion_expression_facial_and_mtoon_field() {
    let base = AppState::default();
    let assert_one = |mutate: fn(&mut AppState)| {
        let mut other = base.clone();
        mutate(&mut other);
        assert_eq!(base.diff_count(&other), 1);
    };
    assert_one(|s| s.camera.yaw_rad = 0.5);
    assert_one(|s| s.camera.pitch_rad = 0.5);
    assert_one(|s| s.camera.distance = 2.0);
    assert_one(|s| s.camera.target.x = 1.0);
    assert_one(|s| s.camera.target.y = 1.0);
    assert_one(|s| s.camera.target.z = 1.0);
    assert_one(|s| s.camera.aspect_ratio = vstrem_domain::AspectRatioPreset::Ultrawide21x9);
    assert_one(|s| s.camera.active_preset = Some(vstrem_domain::CameraPresetSlot::Slot1));
    assert_one(|s| s.motion.breathing_rate_hz = 0.5);
    assert_one(|s| s.motion.breathing_amplitude = UnitFloat::ONE);
    assert_one(|s| s.motion.calibration.inv_rotation = glam::Quat::from_rotation_x(0.3));
    assert_one(|s| {
        let mut cal = s.motion.calibration;
        cal.ref_position.z = 0.2;
        s.motion.calibration = cal;
    });
    assert_one(|s| s.motion.osc_timeout_s = 2.0);
    assert_one(|s| s.motion.osc_status = vstrem_domain::OscStatus::Receiving { port: 9000 });
    assert_one(|s| s.motion.raw_head_rotation = glam::Quat::from_rotation_y(0.2));
    assert_one(|s| s.motion.raw_head_rotation = glam::Quat::from_rotation_z(0.2));
    assert_one(|s| {
        s.motion.raw_head_rotation = glam::Quat::from_xyzw(0.0, 0.0, 0.0, -1.0);
    });
    assert_one(|s| s.motion.raw_root_position.x = 0.1);
}

#[test]
fn stage_diff_detects_every_expression_facial_and_mtoon_field() {
    let base = AppState::default();
    let assert_one = |mutate: fn(&mut AppState)| {
        let mut other = base.clone();
        mutate(&mut other);
        assert_eq!(base.diff_count(&other), 1);
    };
    assert_one(|s| {
        s.expression
            .tracked_blendshapes
            .set(vstrem_domain::ArkitBlendshape::JawOpen, UnitFloat::ONE);
    });
    assert_one(|s| s.expression.available_morph_mask = vstrem_domain::MorphMask::EMPTY);
    assert_one(|s| s.expression.emotion = vstrem_domain::EmotionPreset::Happy);
    assert_one(|s| s.expression.emotion_weight = UnitFloat::ONE);
    assert_one(|s| s.expression.auto_blink = vstrem_domain::AutoBlinkMode::Disabled);
    assert_one(|s| s.expression.tracking_timeout_ms = 500);
    assert_one(|s| s.expression.wink = vstrem_domain::WinkState::Left);
    assert_one(|s| s.facial.profile = vstrem_domain::TrackingProfile::Cinematic);
    assert_one(|s| s.facial.saccades_enabled = false);
    assert_one(|s| s.facial.eyelid_coupling = UnitFloat::ONE);
    assert_one(|s| {
        s.facial.capability = vstrem_domain::FacialRigCapability::UnifiedExpressions;
    });
    assert_one(|s| s.facial.protocol = vstrem_domain::TrackingProtocol::VrcftV2);
    assert_one(|s| s.mtoon.pipeline = vstrem_domain::ShaderPipelineMode::Unlit);
}
