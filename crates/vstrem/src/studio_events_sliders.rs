//! Direct normalized `[0.0, 1.0]` slider drag handlers for `Ambiance` and `Avatar` screens.

use vstrem_core::{BroadcastStore, dispatch_event};
use vstrem_domain::{AppEffect, AppEvent, AppState, SignedUnitFloat, UnitFloat};
use vstrem_i18n::{AmbianceI18nKey, I18nKey, PageI18nKey};

use crate::studio_events_avatar::{current_bone_offset, ensure_selected_spring_group_mut};
use crate::studio_events_props::route_particle_orbital;
use crate::studio_events_types::{PageAction, apply_store_edit};

pub fn route_orbital_drag(
    store: &mut BroadcastStore<AppState>,
    id: vstrem_ui_layout::WidgetId,
    d_az: f32,
    d_el: f32,
) -> PageAction {
    if !d_az.is_finite() || !d_el.is_finite() {
        return PageAction::Unhandled;
    }
    match id.0 {
        5152 => PageAction::Event(AppEvent::CameraOrbit {
            delta_yaw: d_az,
            delta_pitch: d_el,
        }),
        5131 | 5904 => apply_store_edit(store, |st| {
            let az = std::f32::consts::FRAC_PI_2 - st.wind.direction_rad + d_az;
            st.wind.direction_rad =
                (std::f32::consts::FRAC_PI_2 - az).rem_euclid(std::f32::consts::TAU);
        }),
        5132 | 6005 => apply_store_edit(store, |st| {
            let cur = vstrem_domain::SphericalDirection::from_vec3(st.lighting.key_light.direction);
            let next = vstrem_domain::SphericalDirection::new(
                cur.azimuth_rad + d_az,
                cur.elevation_rad + d_el,
            );
            st.lighting.key_light.direction = next.to_unit_vec3();
        }),
        6323 => route_particle_orbital(store, d_az, d_el),
        _ => PageAction::Unhandled,
    }
}

pub fn try_dispatch_live_rotary_or_zoom(
    store: &mut BroadcastStore<AppState>,
    id: u64,
    key: I18nKey,
    val: f32,
) -> Option<Vec<AppEffect>> {
    if id == 5131 {
        let u = UnitFloat::clamped(val);
        drop(store.apply_edit(|st| {
            st.wind.speed = u;
            st.wind.enabled = u.get() > 0.001;
        }));
        return Some(Vec::new());
    }
    if id == 5132 {
        let u = UnitFloat::clamped(val);
        drop(store.apply_edit(|st| st.lighting.key_light.intensity = u));
        return Some(Vec::new());
    }
    if key == I18nKey::Page(PageI18nKey::LiveCameraZoom) {
        let target_dist = val.clamp(0.0, 1.0).mul_add(-3.0, 3.6);
        let cur = if store.shell().route.is_direct_live() {
            store.live().camera.distance
        } else {
            store.staged().camera.distance
        };
        let fx = dispatch_event(store, AppEvent::CameraZoom(target_dist - cur));
        return Some(fx.into_iter().collect());
    }
    None
}

/// Applies an absolute normalized `[0.0, 1.0]` slider drag on `Ambiance` screens (`09`..`11`).
pub fn route_ambiance_slider_set(
    store: &mut BroadcastStore<AppState>,
    a: AmbianceI18nKey,
    val: f32,
) -> PageAction {
    let unit = UnitFloat::clamped(val);
    match a {
        AmbianceI18nKey::WindBaseStrength => apply_store_edit(store, |st| st.wind.speed = unit),
        AmbianceI18nKey::WindTurbulence => {
            apply_store_edit(store, |st| st.wind.gust_strength = unit)
        }
        AmbianceI18nKey::WindGustPeak => apply_store_edit(store, |st| st.wind.gust_peak = unit),
        AmbianceI18nKey::WindGustInterval => {
            apply_store_edit(store, |st| st.wind.gust_interval = unit)
        }
        AmbianceI18nKey::LightMainKeyStrength => {
            apply_store_edit(store, |st| st.lighting.key_light.intensity = unit)
        }
        AmbianceI18nKey::LightAmbientFillPower => {
            apply_store_edit(store, |st| st.lighting.ambient_intensity = unit)
        }
        _ => set_mtoon_slider(store, a, unit),
    }
}

fn set_mtoon_slider(
    store: &BroadcastStore<AppState>,
    a: AmbianceI18nKey,
    unit: UnitFloat,
) -> PageAction {
    let mut mtoon = store.staged().mtoon;
    match a {
        AmbianceI18nKey::ShaderShadeToony => mtoon.shade_toony = unit,
        AmbianceI18nKey::ShaderShadeShift => {
            mtoon.shade_shift = SignedUnitFloat::clamped(unit.get().mul_add(2.0, -1.0));
        }
        AmbianceI18nKey::ShaderRimIntensity => mtoon.rim_intensity = unit,
        AmbianceI18nKey::ShaderRimFresnel => mtoon.rim_fresnel_power = unit,
        AmbianceI18nKey::ShaderRimLift => mtoon.rim_lift = unit,
        AmbianceI18nKey::ShaderOutlineWidth => mtoon.outline_width = unit,
        AmbianceI18nKey::ShaderEmissiveGlow => mtoon.emissive_multiplier = unit.get() * 3.0,
        _ => return PageAction::Unhandled,
    }
    PageAction::Event(AppEvent::SetMToonParams(mtoon))
}

/// Applies an absolute normalized `[0.0, 1.0]` slider drag on `Avatar` `SpringBones` (`screen-05`).
pub fn route_core_page_slider_set(
    store: &mut BroadcastStore<AppState>,
    p: PageI18nKey,
    val: f32,
) -> PageAction {
    let unit = UnitFloat::clamped(val);
    match p {
        PageI18nKey::SpringStiffness => apply_store_edit(store, |st| {
            ensure_selected_spring_group_mut(st).stiffness = unit;
            st.wind.spring_stiffness_scale = unit;
        }),
        PageI18nKey::SpringDamping => apply_store_edit(store, |st| {
            ensure_selected_spring_group_mut(st).damping = unit;
            st.wind.spring_damping = unit;
        }),
        PageI18nKey::SpringGravity => apply_store_edit(store, |st| {
            ensure_selected_spring_group_mut(st).gravity = unit;
            st.wind.gravity_scale = unit;
        }),
        PageI18nKey::KalmanSmoothingTitle => PageAction::Event(AppEvent::SetKalmanSmoothing(unit)),
        PageI18nKey::BoneOffsetX | PageI18nKey::BoneOffsetY | PageI18nKey::BoneOffsetZ => {
            let mut offset = current_bone_offset(store);
            let rad = (unit.get() - 0.5) * core::f32::consts::PI;
            match p {
                PageI18nKey::BoneOffsetX => offset.euler_offset_rad.x = rad,
                PageI18nKey::BoneOffsetY => offset.euler_offset_rad.y = rad,
                _ => offset.euler_offset_rad.z = rad,
            }
            PageAction::Event(AppEvent::SetBoneOffset(offset))
        }
        _ => PageAction::Unhandled,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppEvent, AppState};
    use vstrem_i18n::{AmbianceI18nKey, PageI18nKey};

    use super::{route_ambiance_slider_set, route_core_page_slider_set};
    use crate::studio_events_types::PageAction;

    #[test]
    fn slider_set_updates_lighting_mtoon_and_spring_groups() {
        let mut store = BroadcastStore::new(AppState::default());
        assert!(matches!(
            route_ambiance_slider_set(&mut store, AmbianceI18nKey::LightMainKeyStrength, 0.25),
            PageAction::Applied
        ));
        assert!((store.live().lighting.key_light.intensity.get() - 0.25).abs() < 1e-5);
        assert!(matches!(
            route_ambiance_slider_set(&mut store, AmbianceI18nKey::ShaderRimIntensity, 0.8),
            PageAction::Event(AppEvent::SetMToonParams(m)) if (m.rim_intensity.get() - 0.8).abs() < 1e-5
        ));
        assert!(matches!(
            route_core_page_slider_set(&mut store, PageI18nKey::SpringDamping, 0.7),
            PageAction::Applied
        ));
        assert!((store.live().wind.spring_damping.get() - 0.7).abs() < 1e-5);
        assert_eq!(store.live().spring_groups.len(), 3);
    }
}
