//! Algebraic property-based tests for Safe-Stream Staging (`BroadcastStore`) and studio invariants.

use proptest::prelude::*;
use vstrem_core::{BroadcastStore, StageDiff};
use vstrem_domain::{
    AppState, LightingState, MToonShaderParams, ShaderPipelineMode, SignedUnitFloat,
    SphericalDirection, StagingAction, StudioRoute, UnitFloat, WindPhysicsState,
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
