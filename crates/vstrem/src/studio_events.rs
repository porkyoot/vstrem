//! Shared 14-screen Studio UI event controller used by both live `--studio` and `--app-sandbox`.

use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_core::{BroadcastStore, dispatch_event};
use vstrem_domain::{AppEffect, AppEvent, AppState, StagingAction};
use vstrem_i18n::I18nKey;

use crate::storybook_routes::next_route_for_key;
use crate::studio_events_pages::{route_page_click, route_page_scroll};
use crate::studio_events_sliders::{route_ambiance_slider_set, route_core_page_slider_set};
use crate::studio_events_types::{PageAction, apply_store_edit};

/// Dispatches a batch of [`UiInteractionEvent`]s against a [`BroadcastStore<AppState>`],
/// returning any resulting [`AppEffect`]s for the Imperative Shell (or Storybook logger).
pub fn dispatch_studio_ui_events(
    store: &mut BroadcastStore<AppState>,
    events: &[UiInteractionEvent],
) -> Vec<AppEffect> {
    let mut effects = Vec::new();
    for ev in events {
        match ev {
            UiInteractionEvent::Clicked(_id, key) => {
                effects.extend(dispatch_click(store, *key));
            }
            UiInteractionEvent::Scrolled(_id, key, delta) => {
                if let PageAction::Event(app_ev) = route_page_scroll(store, *key, *delta) {
                    effects.extend(dispatch_event(store, app_ev));
                }
            }
            UiInteractionEvent::SliderDragged(_id, key, val) => {
                effects.extend(dispatch_slider_drag(store, *key, *val));
            }
            UiInteractionEvent::NotchSelected(_id, idx) => {
                let ratio = aspect_ratio_for_notch(*idx);
                effects.extend(dispatch_event(store, AppEvent::SetAspectRatio(ratio)));
            }
            UiInteractionEvent::OrbitalDragged(id, d_az, d_el) => {
                if let PageAction::Event(app_ev) = route_orbital_drag(store, *id, *d_az, *d_el) {
                    effects.extend(dispatch_event(store, app_ev));
                }
            }
            UiInteractionEvent::ColorPicked(_id, lab) => {
                effects.extend(dispatch_event(store, AppEvent::SetAmbientLight(*lab)));
                drop(store.apply_edit(|st| st.lighting.key_light.color = *lab));
            }
            UiInteractionEvent::Hovered(_)
            | UiInteractionEvent::PointerDown(_)
            | UiInteractionEvent::PointerUp(_)
            | UiInteractionEvent::SpringDragged(_, _, _)
            | UiInteractionEvent::TuiFilterSelected(_, _)
            | UiInteractionEvent::TuiSearchChanged(_, _) => {}
        }
    }
    effects
}

const fn aspect_ratio_for_notch(idx: usize) -> vstrem_domain::AspectRatioPreset {
    match idx {
        0 => vstrem_domain::AspectRatioPreset::Ultrawide21x9,
        2 => vstrem_domain::AspectRatioPreset::Classic4x3,
        3 => vstrem_domain::AspectRatioPreset::Square1x1,
        4 => vstrem_domain::AspectRatioPreset::Vertical9x16,
        _ => vstrem_domain::AspectRatioPreset::Widescreen16x9,
    }
}

fn route_orbital_drag(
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
        _ => PageAction::Unhandled,
    }
}

fn dispatch_slider_drag(
    store: &mut BroadcastStore<AppState>,
    key: I18nKey,
    val: f32,
) -> Vec<AppEffect> {
    if key == I18nKey::Page(vstrem_i18n::PageI18nKey::LiveCameraZoom) && val.is_finite() {
        let target_dist = val.clamp(0.0, 1.0).mul_add(-3.0, 3.6);
        let cur = if store.shell().route.is_direct_live() {
            store.live().camera.distance
        } else {
            store.staged().camera.distance
        };
        return dispatch_event(store, AppEvent::CameraZoom(target_dist - cur))
            .into_iter()
            .collect();
    }
    let direct = match key {
        I18nKey::Ambiance(a) => route_ambiance_slider_set(store, a, val),
        I18nKey::Page(p) => route_core_page_slider_set(store, p, val),
        _ => PageAction::Unhandled,
    };
    match direct {
        PageAction::Event(app_ev) => return dispatch_event(store, app_ev).into_iter().collect(),
        PageAction::Applied => return Vec::new(),
        PageAction::Unhandled => {}
    }
    let delta = (val - 0.5) * 0.1;
    if let PageAction::Event(app_ev) = route_page_scroll(store, key, delta) {
        return dispatch_event(store, app_ev).into_iter().collect();
    }
    Vec::new()
}

fn dispatch_click(store: &mut BroadcastStore<AppState>, key: I18nKey) -> Vec<AppEffect> {
    if key == I18nKey::ShellThemeToggle {
        store.update_shell(|s| s.theme_mode = s.theme_mode.toggle());
        return Vec::new();
    }
    if let Some(next_route) = next_route_for_key(key) {
        store.navigate(next_route);
        return Vec::new();
    }
    match key {
        I18nKey::StagingDiscardDraft => {
            return store
                .apply_staging(StagingAction::DiscardDraft)
                .into_iter()
                .collect();
        }
        I18nKey::StagingCommitToLive => {
            return store
                .apply_staging(StagingAction::CommitToLive)
                .into_iter()
                .collect();
        }
        I18nKey::ShellVirtualCamera => {
            store.update_shell(|s| s.virtual_camera_enabled = !s.virtual_camera_enabled);
            return Vec::new();
        }
        I18nKey::ShellInspectorCollapse => {
            store.update_shell(|s| s.inspector_collapsed = !s.inspector_collapsed);
            return Vec::new();
        }
        _ => {}
    }
    match route_page_click(store, key) {
        PageAction::Event(app_ev) => dispatch_event(store, app_ev).into_iter().collect(),
        PageAction::Applied | PageAction::Unhandled => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use vstrem_adapters::ui_painter::UiInteractionEvent;
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppState, AspectRatioPreset, StudioRoute, ThemeMode};
    use vstrem_i18n::{AmbianceI18nKey, I18nKey, PageI18nKey, SystemI18nKey};
    use vstrem_ui_layout::WidgetId;

    use super::dispatch_studio_ui_events;

    #[test]
    fn routes_live_and_staged_controls_without_dummy_fallbacks() {
        let mut store = BroadcastStore::new(AppState::default());

        drop(dispatch_studio_ui_events(
            &mut store,
            &[UiInteractionEvent::Clicked(
                WidgetId(5130),
                I18nKey::Page(PageI18nKey::LiveAspectRatio),
            )],
        ));
        assert_eq!(
            store.live().camera.aspect_ratio,
            AspectRatioPreset::Classic4x3
        );

        drop(dispatch_studio_ui_events(
            &mut store,
            &[UiInteractionEvent::Clicked(
                WidgetId(5001),
                I18nKey::NavSystem,
            )],
        ));
        assert_eq!(store.shell().route, StudioRoute::SystemTelemetryTui);

        drop(dispatch_studio_ui_events(
            &mut store,
            &[UiInteractionEvent::Clicked(
                WidgetId(6415),
                I18nKey::System(SystemI18nKey::Fps120),
            )],
        ));
        assert_eq!(store.staged().system.target_fps_cap, 120);
        assert_eq!(store.live().system.target_fps_cap, 90);
        assert!(!store.staged().wind.enabled);

        let light_before = store.staged().lighting.key_light;
        drop(dispatch_studio_ui_events(
            &mut store,
            &[
                UiInteractionEvent::Scrolled(
                    WidgetId(6008),
                    I18nKey::Ambiance(AmbianceI18nKey::LightMainKeyStrength),
                    0.1,
                ),
                UiInteractionEvent::Clicked(WidgetId(5001), I18nKey::ShellThemeToggle),
            ],
        ));
        let light_after = store.staged().lighting.key_light;
        assert!(light_after.intensity.get() > light_before.intensity.get());
        assert!((store.staged().wind.spring_stiffness_scale.get() - 1.0).abs() < 1e-5);
        assert_eq!(store.shell().theme_mode, ThemeMode::SolarizedLight);
    }
}
