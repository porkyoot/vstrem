//! Typed UI event routing for `Ambiance`, `Props & FX`, and `System` screens (`screen-09`..`14`).

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, AttachedProp, MToonShaderPreset, PropSlot, ScreenColorSync,
    ShaderDebugView, ShaderPipelineMode, SignedUnitFloat, StageFxKind, SystemRuntimeConfig,
    UnitFloat, VramTextureCap,
};
use vstrem_i18n::{AmbianceI18nKey, PropsFxI18nKey, SystemI18nKey};
use vstrem_tokens::TelemetryTokens;

use crate::actor_ops::build_auto_toggle_prop;
use crate::studio_events_types::{PageAction, apply_store_edit};

pub fn route_ambiance_click(
    store: &mut BroadcastStore<AppState>,
    a: AmbianceI18nKey,
) -> PageAction {
    match a {
        AmbianceI18nKey::WindEnableStudio | AmbianceI18nKey::WindPeriodicGusts => {
            apply_store_edit(store, |st| st.wind.enabled = !st.wind.enabled)
        }
        AmbianceI18nKey::WindFireManualGust => apply_store_edit(store, |st| {
            st.wind.enabled = true;
            st.wind.speed = UnitFloat::clamped(0.85);
            st.wind.gust_strength = UnitFloat::clamped(0.95);
            st.wind.gust_phase_rad = std::f32::consts::FRAC_PI_2;
        }),
        AmbianceI18nKey::LightSourceFixedCielab => {
            PageAction::Event(AppEvent::SetScreenColorSync(ScreenColorSync::Off))
        }
        AmbianceI18nKey::LightSourceAutoScreen => {
            PageAction::Event(AppEvent::SetScreenColorSync(ScreenColorSync::Active {
                blend: UnitFloat::clamped(0.5),
            }))
        }
        other => route_shader_click(store, other),
    }
}

const SHADER_PRESETS: [(AmbianceI18nKey, MToonShaderPreset); 4] = [
    (
        AmbianceI18nKey::ShaderPresetAnimeCel,
        MToonShaderPreset::AnimeCel,
    ),
    (
        AmbianceI18nKey::ShaderPresetSoftPastel,
        MToonShaderPreset::SoftPastel,
    ),
    (
        AmbianceI18nKey::ShaderPresetBackRim,
        MToonShaderPreset::BackRim,
    ),
    (
        AmbianceI18nKey::ShaderPresetNightGlow,
        MToonShaderPreset::NightGlow,
    ),
];

fn route_shader_click(store: &mut BroadcastStore<AppState>, a: AmbianceI18nKey) -> PageAction {
    if let Some((_, preset)) = SHADER_PRESETS.iter().find(|(k, _)| *k == a) {
        return PageAction::Event(AppEvent::SetMToonParams(preset.to_params()));
    }
    match a {
        AmbianceI18nKey::ShaderPipelineMToon1 => set_pipeline(store, ShaderPipelineMode::MToon1),
        AmbianceI18nKey::ShaderPipelineLilToon => {
            set_pipeline(store, ShaderPipelineMode::LilToonStyle)
        }
        AmbianceI18nKey::ShaderPipelineUnlit => set_pipeline(store, ShaderPipelineMode::Unlit),
        AmbianceI18nKey::ShaderViewFullRender => set_debug_view(store, ShaderDebugView::FullRender),
        AmbianceI18nKey::ShaderViewIsolateRim => set_debug_view(store, ShaderDebugView::IsolateRim),
        AmbianceI18nKey::ShaderViewIsolateShadow => {
            set_debug_view(store, ShaderDebugView::IsolateShadow)
        }
        _ => PageAction::Unhandled,
    }
}

fn set_debug_view(store: &mut BroadcastStore<AppState>, view: ShaderDebugView) -> PageAction {
    store.update_shell(|s| s.shader_debug_view = view);
    PageAction::Applied
}

const fn set_pipeline(store: &BroadcastStore<AppState>, mode: ShaderPipelineMode) -> PageAction {
    let mut mtoon = store.staged().mtoon;
    mtoon.pipeline = mode;
    PageAction::Event(AppEvent::SetMToonParams(mtoon))
}

pub fn route_ambiance_scroll(
    store: &mut BroadcastStore<AppState>,
    a: AmbianceI18nKey,
    delta: f32,
) -> PageAction {
    match a {
        AmbianceI18nKey::WindBaseStrength | AmbianceI18nKey::WindGustInterval => {
            apply_store_edit(store, |st| {
                st.wind.speed = UnitFloat::clamped(st.wind.speed.get() + delta);
            })
        }
        AmbianceI18nKey::WindTurbulence | AmbianceI18nKey::WindGustPeak => {
            apply_store_edit(store, |st| {
                st.wind.gust_strength = UnitFloat::clamped(st.wind.gust_strength.get() + delta);
            })
        }
        AmbianceI18nKey::LightMainKeyStrength => apply_store_edit(store, |st| {
            let light = &mut st.lighting.key_light;
            light.intensity = UnitFloat::clamped(light.intensity.get() + delta);
        }),
        AmbianceI18nKey::LightAmbientFillPower => apply_store_edit(store, |st| {
            let cur = st.lighting.ambient_intensity.get();
            st.lighting.ambient_intensity = UnitFloat::clamped(cur + delta);
        }),
        AmbianceI18nKey::ShaderShadeShift
        | AmbianceI18nKey::ShaderShadeToony
        | AmbianceI18nKey::ShaderRimIntensity
        | AmbianceI18nKey::ShaderRimFresnel
        | AmbianceI18nKey::ShaderRimLift
        | AmbianceI18nKey::ShaderOutlineWidth
        | AmbianceI18nKey::ShaderEmissiveGlow => scroll_mtoon(store, a, delta),
        _ => PageAction::Unhandled,
    }
}

fn scroll_mtoon(store: &BroadcastStore<AppState>, a: AmbianceI18nKey, delta: f32) -> PageAction {
    let mut mtoon = store.staged().mtoon;
    match a {
        AmbianceI18nKey::ShaderShadeShift => {
            mtoon.shade_shift = SignedUnitFloat::clamped(mtoon.shade_shift.get() + delta);
        }
        AmbianceI18nKey::ShaderShadeToony => {
            mtoon.shade_toony = UnitFloat::clamped(mtoon.shade_toony.get() + delta);
        }
        AmbianceI18nKey::ShaderRimIntensity => {
            mtoon.rim_intensity = UnitFloat::clamped(mtoon.rim_intensity.get() + delta);
        }
        AmbianceI18nKey::ShaderRimFresnel => {
            mtoon.rim_fresnel_power = UnitFloat::clamped(mtoon.rim_fresnel_power.get() + delta);
        }
        AmbianceI18nKey::ShaderRimLift => {
            mtoon.rim_lift = UnitFloat::clamped(mtoon.rim_lift.get() + delta);
        }
        AmbianceI18nKey::ShaderOutlineWidth => {
            mtoon.outline_width = UnitFloat::clamped(mtoon.outline_width.get() + delta);
        }
        _ => {
            mtoon.emissive_multiplier = delta
                .mul_add(2.0, mtoon.emissive_multiplier)
                .clamp(0.0, 4.0);
        }
    }
    PageAction::Event(AppEvent::SetMToonParams(mtoon))
}

pub fn route_props_click(store: &BroadcastStore<AppState>, p: PropsFxI18nKey) -> PageAction {
    match p {
        PropsFxI18nKey::PropsThumbGlasses => toggle_staged_prop(store, "glasses"),
        PropsFxI18nKey::PropsThumbHeadphones => toggle_staged_prop(store, "headphones"),
        PropsFxI18nKey::PropsThumbMic => toggle_staged_prop(store, "mic"),
        PropsFxI18nKey::PropsThumbPlushie => toggle_staged_prop(store, "plushie"),
        PropsFxI18nKey::PropsAnchorRightHand => upsert_anchor_prop(PropSlot::RightHand),
        PropsFxI18nKey::PropsAnchorHead => upsert_anchor_prop(PropSlot::Head),
        PropsFxI18nKey::FxTestBurstReplay | PropsFxI18nKey::FxPresetConfetti => {
            spawn_fx_action(StageFxKind::Confetti)
        }
        PropsFxI18nKey::FxPresetSoapBubbles => spawn_fx_action(StageFxKind::FloatingEmote),
        PropsFxI18nKey::FxPresetStarAura => spawn_fx_action(StageFxKind::Sparkles),
        _ => PageAction::Unhandled,
    }
}

fn toggle_staged_prop(store: &BroadcastStore<AppState>, id: &str) -> PageAction {
    PageAction::Event(build_auto_toggle_prop(store.staged(), id.to_owned()))
}

fn upsert_anchor_prop(slot: PropSlot) -> PageAction {
    PageAction::Event(AppEvent::UpsertProp(AttachedProp {
        id: "active_prop".to_owned(),
        slot,
        local_offset: glam::Vec3::ZERO,
        local_rotation: glam::Quat::IDENTITY,
        visible: true,
    }))
}

pub fn route_system_click(store: &mut BroadcastStore<AppState>, sys: SystemI18nKey) -> PageAction {
    match sys {
        SystemI18nKey::Fps60 => edit_system(store, |s| s.target_fps_cap = 60),
        SystemI18nKey::Fps90 => edit_system(store, |s| s.target_fps_cap = 90),
        SystemI18nKey::Fps120 => edit_system(store, |s| s.target_fps_cap = 120),
        SystemI18nKey::VramNative => edit_system(store, |s| s.vram_cap = VramTextureCap::Native),
        SystemI18nKey::Vram2K => edit_system(store, |s| s.vram_cap = VramTextureCap::Cap2K),
        SystemI18nKey::Vram4K => edit_system(store, |s| s.vram_cap = VramTextureCap::Cap4K),
        SystemI18nKey::SafeguardAutoNormalizeTPose => {
            edit_system(store, |s| s.auto_normalize_tpose = !s.auto_normalize_tpose)
        }
        SystemI18nKey::SafeguardStrictVrm1License => {
            edit_system(store, |s| s.strict_vrm1_license = !s.strict_vrm1_license)
        }
        SystemI18nKey::ActionPurgeShaderCache => {
            tracing::info!("shader_cache_purged");
            PageAction::Applied
        }
        _ => PageAction::Unhandled,
    }
}

fn edit_system(
    store: &mut BroadcastStore<AppState>,
    mutate: impl FnOnce(&mut SystemRuntimeConfig),
) -> PageAction {
    apply_store_edit(store, |st| mutate(&mut st.system))
}

pub fn spawn_fx_action(kind: StageFxKind) -> PageAction {
    PageAction::Event(AppEvent::SpawnStageFx {
        kind,
        tint: TelemetryTokens::solarized_dark().warn,
        ttl_ms: 3_000,
    })
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppState, ShaderPipelineMode};
    use vstrem_i18n::{AmbianceI18nKey, SystemI18nKey};

    use super::{PageAction, route_ambiance_click, route_system_click};

    #[test]
    fn routes_ambiance_and_system_controls() {
        let mut store = BroadcastStore::new(AppState::default());
        assert!(matches!(
            route_system_click(&mut store, SystemI18nKey::Fps90),
            PageAction::Applied
        ));
        assert_eq!(store.live().system.target_fps_cap, 90);
        assert!(matches!(
            route_ambiance_click(&mut store, AmbianceI18nKey::ShaderPipelineUnlit),
            PageAction::Event(vstrem_domain::AppEvent::SetMToonParams(p))
                if p.pipeline == ShaderPipelineMode::Unlit
        ));
    }
}
