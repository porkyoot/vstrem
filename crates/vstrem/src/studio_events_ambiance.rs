//! Typed UI event routing for `Ambiance`, `Props & FX`, and `System` screens (`screen-09`..`14`).

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, MToonShaderPreset, ScreenColorSync, ShaderDebugView, ShaderPipelineMode,
    SignedUnitFloat, SystemRuntimeConfig, UnitFloat, VramTextureCap,
};
use vstrem_i18n::{AmbianceI18nKey, SystemI18nKey};

use crate::studio_events_types::{PageAction, apply_store_edit};

pub fn route_ambiance_click(
    store: &mut BroadcastStore<AppState>,
    a: AmbianceI18nKey,
) -> PageAction {
    match a {
        AmbianceI18nKey::WindEnableStudio => {
            apply_store_edit(store, |st| st.wind.enabled = !st.wind.enabled)
        }
        AmbianceI18nKey::WindPeriodicGusts => {
            apply_store_edit(store, |st| st.wind.periodic_gusts = !st.wind.periodic_gusts)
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
        AmbianceI18nKey::WindBaseStrength => apply_store_edit(store, |st| {
            st.wind.speed = UnitFloat::clamped(st.wind.speed.get() + delta);
        }),
        AmbianceI18nKey::WindTurbulence => apply_store_edit(store, |st| {
            st.wind.gust_strength = UnitFloat::clamped(st.wind.gust_strength.get() + delta);
        }),
        AmbianceI18nKey::WindGustPeak => apply_store_edit(store, |st| {
            st.wind.gust_peak = UnitFloat::clamped(st.wind.gust_peak.get() + delta);
        }),
        AmbianceI18nKey::WindGustInterval => apply_store_edit(store, |st| {
            st.wind.gust_interval = UnitFloat::clamped(st.wind.gust_interval.get() + delta);
        }),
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

const FPS_CAPS: [(SystemI18nKey, u16); 3] = [
    (SystemI18nKey::Fps60, 60),
    (SystemI18nKey::Fps90, 90),
    (SystemI18nKey::Fps120, 120),
];

const VRAM_CAPS: [(SystemI18nKey, VramTextureCap); 3] = [
    (SystemI18nKey::VramNative, VramTextureCap::Native),
    (SystemI18nKey::Vram2K, VramTextureCap::Cap2K),
    (SystemI18nKey::Vram4K, VramTextureCap::Cap4K),
];

pub fn route_system_click(store: &mut BroadcastStore<AppState>, sys: SystemI18nKey) -> PageAction {
    if let Some((_, cap)) = FPS_CAPS.iter().find(|(k, _)| *k == sys) {
        return edit_system(store, |s| s.target_fps_cap = *cap);
    }
    if let Some((_, cap)) = VRAM_CAPS.iter().find(|(k, _)| *k == sys) {
        return edit_system(store, |s| s.vram_cap = *cap);
    }
    match sys {
        SystemI18nKey::SafeguardAutoNormalizeTPose => {
            edit_system(store, |s| s.auto_normalize_tpose = !s.auto_normalize_tpose)
        }
        SystemI18nKey::SafeguardStrictVrm1License => {
            edit_system(store, |s| s.strict_vrm1_license = !s.strict_vrm1_license)
        }
        SystemI18nKey::PortOscIn | SystemI18nKey::PortOscOut | SystemI18nKey::PortIpcWs => {
            route_system_port_edit(store, sys, 1)
        }
        SystemI18nKey::ActionPurgeShaderCache => {
            tracing::info!("shader_cache_purged");
            PageAction::Applied
        }
        _ => PageAction::Unhandled,
    }
}

/// Routes staged port increment/decrement edits on `screen-14` (`OSC In`, `OSC Out`, `IPC`).
pub fn route_system_port_edit(
    store: &mut BroadcastStore<AppState>,
    sys: SystemI18nKey,
    step: i32,
) -> PageAction {
    match sys {
        SystemI18nKey::PortOscIn => {
            edit_system(store, |s| s.osc_in_port = step_port(s.osc_in_port, step))
        }
        SystemI18nKey::PortOscOut => {
            edit_system(store, |s| s.osc_out_port = step_port(s.osc_out_port, step))
        }
        SystemI18nKey::PortIpcWs => {
            edit_system(store, |s| s.ipc_ws_port = step_port(s.ipc_ws_port, step))
        }
        _ => PageAction::Unhandled,
    }
}

fn step_port(port: u16, step: i32) -> u16 {
    let next = i32::from(port).saturating_add(step).clamp(1024, 65_535);
    u16::try_from(next).unwrap_or(port)
}

fn edit_system(
    store: &mut BroadcastStore<AppState>,
    mutate: impl FnOnce(&mut SystemRuntimeConfig),
) -> PageAction {
    apply_store_edit(store, |st| mutate(&mut st.system))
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
