//! Typed UI event routing for `Props & FX` (`screen-12` & `screen-13`) and `screen-14` port staging.

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppState, ParticleColorMode, ParticleEmitMode, ParticleEmitterShape, PropGizmoMode, PropSlot,
    SignedUnitFloat, SphericalDirection, StageFxKind, UnitFloat,
};
use vstrem_i18n::PropsFxI18nKey;
use vstrem_tokens::TelemetryTokens;

pub use crate::studio_events_props_edit::route_props_fx_scroll;
use crate::studio_events_props_edit::{
    ensure_selected_prop_mut, set_selected_prop_anchor, toggle_staged_prop,
};
use crate::studio_events_types::{PageAction, apply_store_edit};

struct PropThumbEntry {
    key: PropsFxI18nKey,
    id: &'static str,
    slot: PropSlot,
}

const PROP_THUMBS: [PropThumbEntry; 4] = [
    PropThumbEntry {
        key: PropsFxI18nKey::PropsThumbGlasses,
        id: "glasses",
        slot: PropSlot::Head,
    },
    PropThumbEntry {
        key: PropsFxI18nKey::PropsThumbHeadphones,
        id: "headphones",
        slot: PropSlot::Head,
    },
    PropThumbEntry {
        key: PropsFxI18nKey::PropsThumbMic,
        id: "mic",
        slot: PropSlot::Desk,
    },
    PropThumbEntry {
        key: PropsFxI18nKey::PropsThumbPlushie,
        id: "plushie",
        slot: PropSlot::RightHand,
    },
];

const PROP_ANCHORS: [(PropsFxI18nKey, PropSlot); 4] = [
    (PropsFxI18nKey::PropsAnchorRightHand, PropSlot::RightHand),
    (PropsFxI18nKey::PropsAnchorHead, PropSlot::Head),
    (PropsFxI18nKey::PropsAnchorChest, PropSlot::Back),
    (PropsFxI18nKey::PropsAnchorWorldSpace, PropSlot::Desk),
];

const EMITTER_SHAPES: [(PropsFxI18nKey, ParticleEmitterShape); 3] = [
    (PropsFxI18nKey::FxShapeCone, ParticleEmitterShape::Cone),
    (PropsFxI18nKey::FxShapeSphere, ParticleEmitterShape::Sphere),
    (PropsFxI18nKey::FxShapeBox, ParticleEmitterShape::Box),
];

/// Routes click events on `screen-12` (`PropsAnchors`) and `screen-13` (`ParticleFxCreator`).
pub fn route_props_fx_click(store: &mut BroadcastStore<AppState>, p: PropsFxI18nKey) -> PageAction {
    if let Some(entry) = PROP_THUMBS.iter().find(|e| e.key == p) {
        return toggle_staged_prop(store, entry.id, entry.slot);
    }
    if let Some((_, slot)) = PROP_ANCHORS.iter().find(|(k, _)| *k == p) {
        return set_selected_prop_anchor(store, *slot);
    }
    if let Some((_, shape)) = EMITTER_SHAPES.iter().find(|(k, _)| *k == p) {
        return edit_particles(store, |pt| pt.emission.shape = *shape);
    }
    match p {
        PropsFxI18nKey::PropsImportGlb => {
            toggle_staged_prop(store, "imported_glb", PropSlot::RightHand)
        }
        PropsFxI18nKey::PropsPhysicsLag => {
            apply_store_edit(store, |st| st.props.physics_lag = !st.props.physics_lag)
        }
        PropsFxI18nKey::PropsGizmoMove => {
            apply_store_edit(store, |st| st.props.gizmo_mode = PropGizmoMode::Move)
        }
        PropsFxI18nKey::PropsGizmoScale => {
            apply_store_edit(store, |st| st.props.gizmo_mode = PropGizmoMode::Scale)
        }
        PropsFxI18nKey::PropsGizmoMoveScale => {
            apply_store_edit(store, |st| st.props.gizmo_mode = PropGizmoMode::MoveScale)
        }
        other => route_particle_mode_or_burst(store, other),
    }
}

fn route_particle_mode_or_burst(
    store: &mut BroadcastStore<AppState>,
    p: PropsFxI18nKey,
) -> PageAction {
    match p {
        PropsFxI18nKey::FxModeContinuous => edit_particles(store, |pt| {
            pt.emission.mode = ParticleEmitMode::ContinuousLoop;
        }),
        PropsFxI18nKey::FxModeOneShot => edit_particles(store, |pt| {
            pt.emission.mode = ParticleEmitMode::OneShotBurst;
        }),
        PropsFxI18nKey::FxColorFixed => edit_particles(store, |pt| {
            pt.appearance.color_mode =
                ParticleColorMode::Fixed(TelemetryTokens::solarized_dark().debug);
        }),
        PropsFxI18nKey::FxColorOverTime => edit_particles(store, |pt| {
            let t = TelemetryTokens::solarized_dark();
            pt.appearance.color_mode = ParticleColorMode::OverTime {
                start: t.warn,
                end: t.error,
            };
        }),
        PropsFxI18nKey::FxTestBurstReplay | PropsFxI18nKey::FxPresetConfetti => {
            spawn_particle_burst(store, StageFxKind::Confetti)
        }
        PropsFxI18nKey::FxPresetSoapBubbles => {
            spawn_particle_burst(store, StageFxKind::FloatingEmote)
        }
        PropsFxI18nKey::FxPresetStarAura => spawn_particle_burst(store, StageFxKind::Sparkles),
        _ => PageAction::Unhandled,
    }
}

/// Routes slider drag values `[0.0, 1.0]` for `screen-12` and `screen-13`.
pub fn route_props_fx_slider(
    store: &mut BroadcastStore<AppState>,
    p: PropsFxI18nKey,
    val: f32,
) -> PageAction {
    if !val.is_finite() {
        return PageAction::Unhandled;
    }
    let v = val.clamp(0.0, 1.0);
    match p {
        PropsFxI18nKey::PropsUniformScale => apply_store_edit(store, |st| {
            let prop = ensure_selected_prop_mut(st);
            prop.scale = v.mul_add(2.5, 0.25);
        }),
        PropsFxI18nKey::FxEmissionRate => edit_particles(store, |pt| {
            pt.emission.rate_per_sec = v.mul_add(58.0, 2.0);
        }),
        PropsFxI18nKey::FxLifetimeJitter => edit_particles(store, |pt| {
            pt.emission.lifetime_jitter = UnitFloat::clamped(v);
        }),
        PropsFxI18nKey::FxStartSpeed => edit_particles(store, |pt| {
            pt.motion.start_speed = v * 5.0;
        }),
        PropsFxI18nKey::FxGravityBuoyancy => edit_particles(store, |pt| {
            pt.motion.gravity_scale = SignedUnitFloat::clamped(v.mul_add(2.0, -1.0));
        }),
        _ => PageAction::Unhandled,
    }
}

/// Routes orbital force drag (`WidgetId(6323)`) for `screen-13`.
pub fn route_particle_orbital(
    store: &mut BroadcastStore<AppState>,
    d_az: f32,
    d_el: f32,
) -> PageAction {
    edit_particles(store, |pt| {
        let cur = pt.motion.force_direction;
        pt.motion.force_direction =
            SphericalDirection::new(cur.azimuth_rad + d_az, cur.elevation_rad + d_el);
    })
}

/// Spawns a visible burst of 12 `StageFx` particles respecting `particle_preset` shape, lifetime, speed & tint.
pub fn spawn_particle_burst(store: &mut BroadcastStore<AppState>, kind: StageFxKind) -> PageAction {
    apply_store_edit(store, |st| {
        for _ in 0..12 {
            vstrem_core::particle_synth::spawn_synthesized_particle(
                &mut st.stage_fx,
                &st.particle_preset,
                &mut st.rng,
                kind,
            );
        }
    })
}

fn edit_particles(
    store: &mut BroadcastStore<AppState>,
    mutate: impl FnOnce(&mut vstrem_domain::ParticleFxPreset),
) -> PageAction {
    apply_store_edit(store, |st| mutate(&mut st.particle_preset))
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppState, ParticleEmitterShape, PropsFxSubView, StudioRoute};
    use vstrem_i18n::PropsFxI18nKey;

    use super::{route_props_fx_click, route_props_fx_slider};

    #[test]
    fn routes_particle_synth_burst_cleanly() {
        let mut store = BroadcastStore::new(AppState::default());
        store.navigate(StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator));
        drop(route_props_fx_click(
            &mut store,
            PropsFxI18nKey::FxShapeSphere,
        ));
        assert_eq!(
            store.staged().particle_preset.emission.shape,
            ParticleEmitterShape::Sphere
        );
        drop(route_props_fx_slider(
            &mut store,
            PropsFxI18nKey::FxEmissionRate,
            0.5,
        ));
        assert!(store.staged().particle_preset.emission.rate_per_sec > 20.0);
        drop(route_props_fx_click(
            &mut store,
            PropsFxI18nKey::FxTestBurstReplay,
        ));
        assert_eq!(store.staged().stage_fx.active.len(), 12);
    }
}
