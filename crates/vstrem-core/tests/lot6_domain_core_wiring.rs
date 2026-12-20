//! Lot 6 TDD verification of pure domain fields and `vstrem-core` physics wiring.

use glam::Vec3;
use proptest::prelude::*;
use vstrem_core::{BroadcastStore, StageDiff, dispatch_event, reduce};
use vstrem_domain::{
    AppEffect, AppEvent, AppState, AvatarSubView, BoneGizmoMode, DeltaTime, DomainError,
    EmotionPreset, ExpressionBlendMode, FaceCameraSource, HumanoidBone, MToonShaderPreset,
    ParticleEmitMode, ParticleEmitterShape, PropGizmoMode, SignedUnitFloat, SphericalDirection,
    StudioRoute, UnitFloat, VrmVersion,
};

#[test]
fn expression_tick_uses_spring1d_stiffness_damping_and_distinct_blink_params()
-> Result<(), DomainError> {
    let dt = DeltaTime::new(0.016)?;
    let mut slow = AppState::default();
    slow.tracking_tuning.transition_stiffness = 70.0;
    slow.tracking_tuning.transition_damping = 1.4;
    slow.expression.emotion = EmotionPreset::Happy;
    slow.expression.emotion_weight = UnitFloat::ONE;

    let mut fast_underdamped = slow.clone();
    fast_underdamped.tracking_tuning.transition_stiffness = 760.0;
    fast_underdamped.tracking_tuning.transition_damping = 0.25;

    let (slow_t1, _) = reduce(&slow, AppEvent::Tick(dt));
    let (fast_t1, _) = reduce(&fast_underdamped, AppEvent::Tick(dt));
    assert!(
        fast_t1.expression.current_emotion_weight.get()
            > slow_t1.expression.current_emotion_weight.get() + 0.05,
        "760 stiffness must accelerate faster than 70 stiffness"
    );
    assert!(fast_t1.expression.emotion_velocity > slow_t1.expression.emotion_velocity);

    // Underdamped (zeta=0.25) builds higher peak velocity / overshoots internal spring vs overdamped
    let mut cur_fast = fast_underdamped;
    let mut max_vel = 0.0_f32;
    for _ in 0..40 {
        let (next, _) = reduce(&cur_fast, AppEvent::Tick(dt));
        max_vel = max_vel.max(next.expression.emotion_velocity.abs());
        cur_fast = next;
    }
    assert!(max_vel > 1.0);
    assert!((cur_fast.expression.current_emotion_weight.get() - 1.0).abs() < 0.15);

    // Distinct blink_interval vs blink_speed
    let mut fast_blink = AppState::default();
    fast_blink.expression.blink_speed = UnitFloat::ONE; // fastest pulse (~0.08s)
    fast_blink.expression.blink_interval = UnitFloat::ZERO; // shortest interval (~1.2s)
    fast_blink.expression.blink_timer_s = 0.01;

    let mut slow_blink = AppState::default();
    slow_blink.expression.blink_speed = UnitFloat::ZERO; // slowest pulse (~0.28s)
    slow_blink.expression.blink_interval = UnitFloat::ONE; // longest interval (~6.0s)
    slow_blink.expression.blink_timer_s = 0.01;

    for _ in 0..8 {
        (fast_blink, _) = reduce(&fast_blink, AppEvent::Tick(DeltaTime::new(0.02)?));
        (slow_blink, _) = reduce(&slow_blink, AppEvent::Tick(DeltaTime::new(0.02)?));
    }
    // fast_blink finished its pulse and reset blink_timer_s, while slow_blink is still mid-blink!
    assert!(fast_blink.expression.blink_phase_s.abs() < f32::EPSILON);
    assert!(slow_blink.expression.blink_phase_s > 0.0);
    assert!(fast_blink.expression.blink_timer_s < 3.0);
    Ok(())
}

#[test]
fn stage_fx_tick_wires_continuous_emission_shapes_jitter_and_motion_forces()
-> Result<(), DomainError> {
    let dt = DeltaTime::new(0.05)?;
    let mut cone = AppState::default();
    cone.particle_preset.emission.mode = ParticleEmitMode::ContinuousLoop;
    cone.particle_preset.emission.shape = ParticleEmitterShape::Cone;
    cone.particle_preset.emission.rate_per_sec = 40.0;
    cone.particle_preset.emission.lifetime_s = 1.5;
    cone.particle_preset.emission.lifetime_jitter = UnitFloat::clamped(0.5);
    cone.particle_preset.motion.start_speed = 3.0;
    cone.particle_preset.motion.gravity_scale = SignedUnitFloat::clamped(-1.0); // upward buoyancy
    cone.particle_preset.motion.force_direction = SphericalDirection::new(1.57, 0.0); // +X
    cone.particle_preset.motion.air_drag = UnitFloat::ZERO;

    let mut sphere = cone.clone();
    sphere.particle_preset.emission.shape = ParticleEmitterShape::Sphere;
    let mut bx = cone.clone();
    bx.particle_preset.emission.shape = ParticleEmitterShape::Box;

    for _ in 0..6 {
        (cone, _) = reduce(&cone, AppEvent::Tick(dt));
        (sphere, _) = reduce(&sphere, AppEvent::Tick(dt));
        (bx, _) = reduce(&bx, AppEvent::Tick(dt));
    }
    assert!(cone.stage_fx.active.len() >= 10);
    assert_ne!(
        cone.stage_fx.active[0].position,
        sphere.stage_fx.active[0].position
    );
    assert_ne!(
        sphere.stage_fx.active[0].position,
        bx.stage_fx.active[0].position
    );

    // Buoyancy (-1.0 gravity_scale) + +X orbital force accelerates +Y and +X; high air_drag damps speed
    let mut dragged = cone.clone();
    dragged.particle_preset.motion.air_drag = UnitFloat::ONE;
    let (no_drag_next, _) = reduce(&cone, AppEvent::Tick(dt));
    let (dragged_next, _) = reduce(&dragged, AppEvent::Tick(dt));
    assert!(no_drag_next.stage_fx.active[0].velocity.y > cone.stage_fx.active[0].velocity.y);
    assert!(no_drag_next.stage_fx.active[0].velocity.x > cone.stage_fx.active[0].velocity.x);
    assert!(
        dragged_next.stage_fx.active[0].velocity.length()
            < no_drag_next.stage_fx.active[0].velocity.length()
    );
    Ok(())
}

#[test]
fn avatar_library_staging_dispatch_and_distinct_domain_enums_work() {
    let mut store = BroadcastStore::new(AppState::default());
    store.navigate(StudioRoute::Avatar(AvatarSubView::Library));
    assert_eq!(store.staged().avatar_library.entries.len(), 4);
    assert_eq!(
        store.staged().avatar_library.entries[0].version,
        VrmVersion::Vrm10
    );
    assert_eq!(
        store.staged().avatar_library.entries[1].version,
        VrmVersion::Vrm0x
    );

    let target_path = store.staged().avatar_library.entries[1].path.clone();
    let effects = dispatch_event(
        &mut store,
        AppEvent::LoadAvatarRequested(target_path.clone()),
    );
    assert_eq!(
        effects.as_slice(),
        &[AppEffect::LoadVrmFromDisk(target_path.clone())]
    );
    assert_eq!(store.staged().avatar_path.as_ref(), Some(&target_path));

    assert_eq!(HumanoidBone::LeftUpperArm.label(), "LeftUpperArm");
    assert_eq!(BoneGizmoMode::Translate.index(), 1);
    assert_eq!(FaceCameraSource::Vmc.index(), 1);
    assert_eq!(ExpressionBlendMode::Exclusive.index(), 2);
    assert_eq!(PropGizmoMode::MoveScale.index(), 2);
    assert!(MToonShaderPreset::NightGlow.matches_params(MToonShaderPreset::NightGlow.to_params()));
    assert!(!MToonShaderPreset::NightGlow.matches_params(MToonShaderPreset::AnimeCel.to_params()));

    let base = AppState::default();
    let mut w = base.clone();
    w.wind.periodic_gusts = !base.wind.periodic_gusts;
    assert_eq!(base.diff_count(&w), 1);
    assert_ne!(Vec3::ZERO, Vec3::ONE);
}

proptest! {
    #[test]
    fn proptest_multi_tick_expression_spring_and_particles_remain_bounded(
        stiffness in 60.0_f32..=800.0,
        damping in 0.2_f32..=1.8,
        rate in 1.0_f32..=60.0,
        speed in 0.1_f32..=5.0,
        grav in -1.0_f32..=1.0,
        drag in 0.0_f32..=1.0,
    ) {
        let mut st = AppState::default();
        st.tracking_tuning.transition_stiffness = stiffness;
        st.tracking_tuning.transition_damping = damping;
        st.expression.emotion = EmotionPreset::Happy;
        st.expression.emotion_weight = UnitFloat::clamped(0.8);
        st.particle_preset.emission.mode = ParticleEmitMode::ContinuousLoop;
        st.particle_preset.emission.rate_per_sec = rate;
        st.particle_preset.motion.start_speed = speed;
        st.particle_preset.motion.gravity_scale = SignedUnitFloat::clamped(grav);
        st.particle_preset.motion.air_drag = UnitFloat::clamped(drag);

        if let Ok(dt) = DeltaTime::new(0.016) {
            for _ in 0..45 {
                let (next, _) = reduce(&st, AppEvent::Tick(dt));
                prop_assert!(next.expression.current_emotion_weight.get().is_finite());
                prop_assert!(next.expression.emotion_velocity.is_finite());
                prop_assert!(next.stage_fx.active.len() <= usize::from(next.stage_fx.max_entities));
                for p in &next.stage_fx.active {
                    prop_assert!(p.position.is_finite() && p.velocity.is_finite());
                }
                st = next;
            }
            prop_assert!((st.expression.current_emotion_weight.get() - 0.8).abs() < 0.25);
        }
    }
}
