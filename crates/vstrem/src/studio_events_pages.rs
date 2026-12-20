//! Typed UI event routing for `Live` and `Avatar` screens (`screen-01`..`05`).

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, AspectRatioPreset, CameraPresetSlot, ScreenColorSync, StageFxKind,
    UnitFloat,
};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::actor_ops::build_auto_toggle_prop;
use crate::studio_events_ambiance::{
    route_ambiance_click, route_ambiance_scroll, route_system_click, route_system_port_edit,
};
use crate::studio_events_avatar::{
    current_bone_offset, ensure_selected_spring_group_mut, route_osc_and_bone_click,
    route_turntable_and_spring_click,
};
use crate::studio_events_face::{route_face_click, route_face_scroll};
use crate::studio_events_props::{
    route_props_fx_click, route_props_fx_scroll, spawn_particle_burst,
};
use crate::studio_events_types::{PageAction, apply_store_edit};

const ASPECT_CYCLE: [AspectRatioPreset; 5] = [
    AspectRatioPreset::Ultrawide21x9,
    AspectRatioPreset::Widescreen16x9,
    AspectRatioPreset::Classic4x3,
    AspectRatioPreset::Square1x1,
    AspectRatioPreset::Vertical9x16,
];

const CORE_CLICK_FX: [(PageI18nKey, StageFxKind); 4] = [
    (PageI18nKey::LiveFxConfetti, StageFxKind::Confetti),
    (PageI18nKey::LiveFxSparkles, StageFxKind::Sparkles),
    (PageI18nKey::LiveFxSpotlight, StageFxKind::SpotlightSweep),
    (PageI18nKey::LiveFxHearts, StageFxKind::FloatingEmote),
];

const CORE_CLICK_PRESETS: [(PageI18nKey, CameraPresetSlot); 4] = [
    (PageI18nKey::LivePresetBust, CameraPresetSlot::Slot1),
    (PageI18nKey::LivePresetCloseUp, CameraPresetSlot::Slot2),
    (PageI18nKey::LivePresetFullBody, CameraPresetSlot::Slot3),
    (PageI18nKey::LivePresetDesk, CameraPresetSlot::Slot4),
];

const CORE_CLICK_PROPS: [(PageI18nKey, &str); 3] = [
    (PageI18nKey::LivePropHeadphones, "headphones"),
    (PageI18nKey::LivePropMic, "mic"),
    (PageI18nKey::LivePropGlasses, "glasses"),
];

fn step_aspect_ratio(current: AspectRatioPreset, step: isize) -> AspectRatioPreset {
    let idx = ASPECT_CYCLE.iter().position(|&a| a == current).unwrap_or(1);
    let len = isize::try_from(ASPECT_CYCLE.len()).unwrap_or(5);
    let next = (isize::try_from(idx).unwrap_or(1) + step).rem_euclid(len);
    ASPECT_CYCLE[usize::try_from(next).unwrap_or(1)]
}

pub fn route_page_click(
    store: &mut BroadcastStore<AppState>,
    id: vstrem_ui_layout::WidgetId,
    key: I18nKey,
) -> PageAction {
    if (5206..=5209).contains(&id.0) {
        let slot = usize::try_from(id.0 - 5206).unwrap_or(0);
        let lib = &store.staged().avatar_library;
        if let Some(entry) = lib.entries.get(slot)
            && lib.matches_version(entry.version)
        {
            return PageAction::Event(AppEvent::LoadAvatarRequested(entry.path.clone()));
        }
        return PageAction::Unhandled;
    }
    match key {
        I18nKey::Page(p) => route_core_page_click(store, p),
        I18nKey::Face(f) => route_face_click(store, f),
        I18nKey::Ambiance(a) => route_ambiance_click(store, a),
        I18nKey::PropsFx(p) => route_props_fx_click(store, p),
        I18nKey::System(s) => route_system_click(store, s),
        _ => PageAction::Unhandled,
    }
}

pub fn route_page_scroll(
    store: &mut BroadcastStore<AppState>,
    key: I18nKey,
    delta: f32,
) -> PageAction {
    if !delta.is_finite() {
        return PageAction::Unhandled;
    }
    match key {
        I18nKey::OrbitalElevationLabel => PageAction::Event(AppEvent::CameraOrbit {
            delta_yaw: 0.0,
            delta_pitch: delta * 1.5,
        }),
        I18nKey::OrbitalSphereRole => apply_store_edit(store, |st| {
            st.wind.direction_rad = delta
                .mul_add(3.0, st.wind.direction_rad)
                .rem_euclid(std::f32::consts::TAU);
        }),
        I18nKey::Page(p) => route_core_page_scroll(store, p, delta),
        I18nKey::Face(f) => route_face_scroll(store, f, delta),
        I18nKey::Ambiance(a) => route_ambiance_scroll(store, a, delta),
        I18nKey::PropsFx(p) => route_props_fx_scroll(store, p, delta),
        I18nKey::System(s) => route_system_port_edit(store, s, if delta >= 0.0 { 1 } else { -1 }),
        _ => PageAction::Unhandled,
    }
}

fn route_core_page_click(store: &mut BroadcastStore<AppState>, p: PageI18nKey) -> PageAction {
    if let Some((_, slot)) = CORE_CLICK_PRESETS.iter().find(|(k, _)| *k == p) {
        return PageAction::Event(AppEvent::SelectCameraPreset(*slot));
    }
    if let Some((_, kind)) = CORE_CLICK_FX.iter().find(|(k, _)| *k == p) {
        return spawn_particle_burst(store, *kind);
    }
    if let Some((_, id)) = CORE_CLICK_PROPS.iter().find(|(k, _)| *k == p) {
        return PageAction::Event(build_auto_toggle_prop(store.live(), (*id).to_owned()));
    }
    route_core_page_toggle(store, p)
}

fn route_core_page_toggle(store: &mut BroadcastStore<AppState>, p: PageI18nKey) -> PageAction {
    match p {
        PageI18nKey::LiveAspectRatio => {
            let next = step_aspect_ratio(store.live().camera.aspect_ratio, 1);
            PageAction::Event(AppEvent::SetAspectRatio(next))
        }
        PageI18nKey::LiveCameraProjection => PageAction::Event(AppEvent::ToggleCameraProjection),
        PageI18nKey::LiveAutoScreenSync => toggle_screen_sync(store),
        other => match route_osc_and_bone_click(store, other) {
            PageAction::Unhandled => route_turntable_and_spring_click(store, other),
            action => action,
        },
    }
}

const fn toggle_screen_sync(store: &BroadcastStore<AppState>) -> PageAction {
    let enabled = matches!(store.live().lighting.screen_sync, ScreenColorSync::Off);
    let sync = if enabled {
        ScreenColorSync::Active {
            blend: UnitFloat::clamped(0.5),
        }
    } else {
        ScreenColorSync::Off
    };
    PageAction::Event(AppEvent::SetScreenColorSync(sync))
}

fn route_core_page_scroll(
    store: &mut BroadcastStore<AppState>,
    p: PageI18nKey,
    delta: f32,
) -> PageAction {
    match p {
        PageI18nKey::LiveAspectRatio => {
            let step = if delta >= 0.0 { 1 } else { -1 };
            PageAction::Event(AppEvent::SetAspectRatio(step_aspect_ratio(
                store.live().camera.aspect_ratio,
                step,
            )))
        }
        PageI18nKey::LiveCameraZoom => PageAction::Event(AppEvent::CameraZoom(-delta * 2.0)),
        PageI18nKey::SpringStiffness => apply_store_edit(store, |st| {
            let g = ensure_selected_spring_group_mut(st);
            g.stiffness = UnitFloat::clamped(g.stiffness.get() + delta);
            st.wind.spring_stiffness_scale = g.stiffness;
        }),
        PageI18nKey::SpringDamping => apply_store_edit(store, |st| {
            let g = ensure_selected_spring_group_mut(st);
            g.damping = UnitFloat::clamped(g.damping.get() + delta);
            st.wind.spring_damping = g.damping;
        }),
        PageI18nKey::SpringGravity => apply_store_edit(store, |st| {
            let g = ensure_selected_spring_group_mut(st);
            g.gravity = UnitFloat::clamped(g.gravity.get() + delta);
            st.wind.gravity_scale = g.gravity;
        }),
        PageI18nKey::KalmanSmoothingTitle => {
            let tuning = store.staged().tracking_tuning;
            let cur = tuning.kalman_smoothing.get();
            PageAction::Event(AppEvent::SetKalmanSmoothing(UnitFloat::clamped(
                cur + delta,
            )))
        }
        PageI18nKey::BoneOffsetX | PageI18nKey::BoneOffsetY | PageI18nKey::BoneOffsetZ => {
            scroll_bone_offset(store, p, delta)
        }
        _ => PageAction::Unhandled,
    }
}

fn scroll_bone_offset(store: &BroadcastStore<AppState>, p: PageI18nKey, delta: f32) -> PageAction {
    let mut offset = current_bone_offset(store);
    let step = delta * 3.0;
    let limit = core::f32::consts::FRAC_PI_2;
    match p {
        PageI18nKey::BoneOffsetX => {
            offset.euler_offset_rad.x = (offset.euler_offset_rad.x + step).clamp(-limit, limit);
        }
        PageI18nKey::BoneOffsetY => {
            offset.euler_offset_rad.y = (offset.euler_offset_rad.y + step).clamp(-limit, limit);
        }
        _ => {
            offset.euler_offset_rad.z = (offset.euler_offset_rad.z + step).clamp(-limit, limit);
        }
    }
    PageAction::Event(AppEvent::SetBoneOffset(offset))
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppEvent, AppState, CameraPresetSlot};
    use vstrem_i18n::{I18nKey, PageI18nKey};

    use super::{PageAction, route_page_click, route_page_scroll};

    #[test]
    fn routes_presets_and_zoom_scroll() {
        let mut store = BroadcastStore::new(AppState::default());
        assert!(matches!(
            route_page_click(
                &mut store,
                vstrem_ui_layout::WidgetId(5103),
                I18nKey::Page(PageI18nKey::LivePresetCloseUp)
            ),
            PageAction::Event(AppEvent::SelectCameraPreset(CameraPresetSlot::Slot2))
        ));
        assert!(matches!(
            route_page_scroll(&mut store, I18nKey::Page(PageI18nKey::LiveCameraZoom), 0.5),
            PageAction::Event(AppEvent::CameraZoom(_))
        ));
    }
}
