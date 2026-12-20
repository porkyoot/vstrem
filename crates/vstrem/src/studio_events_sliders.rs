//! Direct normalized `[0.0, 1.0]` slider drag handlers for `Ambiance` and `Avatar` screens.

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, HumanoidBone, OscChannel, SignedUnitFloat, SpringBoneGroup,
    SymmetricBoneOffset, TurntableState, UnitFloat,
};
use vstrem_i18n::{AmbianceI18nKey, PageI18nKey};

use crate::studio_events_types::{PageAction, apply_store_edit};

const EDITABLE_BONES: [HumanoidBone; 5] = [
    HumanoidBone::LeftUpperArm,
    HumanoidBone::LeftLowerArm,
    HumanoidBone::Head,
    HumanoidBone::Spine,
    HumanoidBone::LeftHand,
];

fn next_editable_bone(current: HumanoidBone) -> HumanoidBone {
    let idx = EDITABLE_BONES
        .iter()
        .position(|&b| b == current)
        .unwrap_or(0);
    EDITABLE_BONES[(idx + 1) % EDITABLE_BONES.len()]
}

/// Returns the active selected bone offset (or zero default with current mirror symmetry).
pub fn current_bone_offset(store: &BroadcastStore<AppState>) -> SymmetricBoneOffset {
    let bone = store.staged().tracking_tuning.selected_bone;
    let mirror = store.staged().tracking_tuning.bone_mirror_symmetry;
    store
        .staged()
        .bone_offsets
        .get(&bone)
        .copied()
        .unwrap_or(SymmetricBoneOffset {
            bone,
            euler_offset_rad: glam::Vec3::ZERO,
            mirror_symmetry: mirror,
        })
}

/// Routes `screen-03` OSC channel toggles and `screen-04` bone selector/reset/mirror clicks.
pub fn route_osc_and_bone_click(store: &BroadcastStore<AppState>, p: PageI18nKey) -> PageAction {
    let mask = store.staged().tracking_tuning.osc_channels;
    match p {
        PageI18nKey::OscChannelBody => {
            PageAction::Event(AppEvent::SetOscChannelMask(mask.toggle(OscChannel::Body)))
        }
        PageI18nKey::OscChannelHands => {
            PageAction::Event(AppEvent::SetOscChannelMask(mask.toggle(OscChannel::Hands)))
        }
        PageI18nKey::OscChannelFace => {
            PageAction::Event(AppEvent::SetOscChannelMask(mask.toggle(OscChannel::Face)))
        }
        PageI18nKey::BoneSelectorTitle => PageAction::Event(AppEvent::SelectBoneOffset(
            next_editable_bone(store.staged().tracking_tuning.selected_bone),
        )),
        PageI18nKey::BoneResetSelected => PageAction::Event(AppEvent::ResetBoneOffset(
            store.staged().tracking_tuning.selected_bone,
        )),
        PageI18nKey::BoneResetAll => PageAction::Event(AppEvent::ResetAllBoneOffsets),
        PageI18nKey::BoneMirrorSymmetry => {
            let prev = current_bone_offset(store);
            PageAction::Event(AppEvent::SetBoneOffset(SymmetricBoneOffset {
                mirror_symmetry: !prev.mirror_symmetry,
                ..prev
            }))
        }
        _ => PageAction::Unhandled,
    }
}

/// Applies an absolute normalized `[0.0, 1.0]` slider drag on `Ambiance` screens (`09`..`11`).
pub fn route_ambiance_slider_set(
    store: &mut BroadcastStore<AppState>,
    a: AmbianceI18nKey,
    val: f32,
) -> PageAction {
    let unit = UnitFloat::clamped(val);
    match a {
        AmbianceI18nKey::WindBaseStrength | AmbianceI18nKey::WindGustInterval => {
            apply_store_edit(store, |st| st.wind.speed = unit)
        }
        AmbianceI18nKey::WindTurbulence | AmbianceI18nKey::WindGustPeak => {
            apply_store_edit(store, |st| st.wind.gust_strength = unit)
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

/// Synchronizes global wind/spring sliders into the primary `SpringBoneGroup` entry.
pub fn sync_first_spring_group(st: &mut AppState) {
    if st.spring_groups.is_empty() {
        st.spring_groups.push(SpringBoneGroup {
            name: "Hair".to_owned(),
            stiffness: st.wind.spring_stiffness_scale,
            damping: st.wind.spring_damping,
            gravity: st.wind.gravity_scale,
            affected_by_wind: st.wind.enabled,
        });
    } else if let Some(g) = st.spring_groups.first_mut() {
        g.stiffness = st.wind.spring_stiffness_scale;
        g.damping = st.wind.spring_damping;
        g.gravity = st.wind.gravity_scale;
        g.affected_by_wind = st.wind.enabled;
    }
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
            st.wind.spring_stiffness_scale = unit;
            sync_first_spring_group(st);
        }),
        PageI18nKey::SpringDamping => apply_store_edit(store, |st| {
            st.wind.spring_damping = unit;
            sync_first_spring_group(st);
        }),
        PageI18nKey::SpringGravity => apply_store_edit(store, |st| {
            st.wind.gravity_scale = unit;
            sync_first_spring_group(st);
        }),
        PageI18nKey::KalmanSmoothingTitle => PageAction::Event(AppEvent::SetKalmanSmoothing(unit)),
        PageI18nKey::BoneOffsetX | PageI18nKey::BoneOffsetY | PageI18nKey::BoneOffsetZ => {
            let bone = store.staged().tracking_tuning.selected_bone;
            let mirror = store.staged().tracking_tuning.bone_mirror_symmetry;
            let mut offset =
                store
                    .staged()
                    .bone_offsets
                    .get(&bone)
                    .copied()
                    .unwrap_or(SymmetricBoneOffset {
                        bone,
                        euler_offset_rad: glam::Vec3::ZERO,
                        mirror_symmetry: mirror,
                    });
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

/// Routes `screen-02` turntable and `screen-05` `SpringBone` clicks.
pub fn route_turntable_and_spring_click(
    store: &mut BroadcastStore<AppState>,
    p: PageI18nKey,
) -> PageAction {
    match p {
        PageI18nKey::AvatarTurntablePlayPause => {
            store.update_shell(|s| s.turntable = s.turntable.toggle_play());
            PageAction::Applied
        }
        PageI18nKey::AvatarTurntableSpeed05x => {
            store.update_shell(|s| s.turntable = TurntableState::Playing05x);
            PageAction::Applied
        }
        PageI18nKey::AvatarTurntableSpeed10x => {
            store.update_shell(|s| s.turntable = TurntableState::Playing10x);
            PageAction::Applied
        }
        PageI18nKey::SpringAffectedByWind => apply_store_edit(store, |st| {
            st.wind.enabled = !st.wind.enabled;
            if let Some(g) = st.spring_groups.first_mut() {
                g.affected_by_wind = st.wind.enabled;
            }
        }),
        PageI18nKey::SpringTriggerTestGust => apply_store_edit(store, |st| {
            st.wind.enabled = true;
            st.wind.speed = UnitFloat::clamped(0.85);
            st.wind.gust_strength = UnitFloat::clamped(0.95);
            st.wind.gust_phase_rad = std::f32::consts::FRAC_PI_2;
        }),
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
        assert_eq!(store.live().spring_groups.len(), 1);
    }
}
