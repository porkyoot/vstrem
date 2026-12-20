//! Event dispatch synchronizing `StorybookPlaygroundState` and `BroadcastStore<AppState>`.

use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_ui_layout::storybook::{PlaygroundEvent, reduce_storybook};

use super::session::StorybookSession;
use crate::storybook_routes::{route_for_story, story_for_route};
use crate::studio_events::dispatch_studio_ui_events;

fn sync_fixture_from_store(session: &mut StorybookSession) {
    let fixture = &mut session.playground.fixture;
    fixture.shell = *session.store.shell();
    session.theme_mode = session.store.shell().theme_mode;
    if let Some(sid) = story_for_route(session.store.shell().route)
        && session.selected_story_id.starts_with("pages/")
    {
        session.selected_story_id = sid;
    }
    if session.selected_story_id.starts_with("pages/") {
        fixture.staged_diff_count = session.store.staged_diff_count();
        let wind = session.store.staged().wind;
        fixture.switch_checked = wind.enabled;
        fixture.slider_value = wind.spring_stiffness_scale;
        fixture.system = session.store.staged().system;
        fixture.mtoon = session.store.staged().mtoon;
        let lighting = &session.store.staged().lighting;
        fixture.staged_color = lighting.key_light.color;
    }
}

fn to_editor_or_tui_event(ev: &UiInteractionEvent) -> PlaygroundEvent {
    match ev {
        UiInteractionEvent::NotchSelected(id, idx) => PlaygroundEvent::NotchSelected(*id, *idx),
        UiInteractionEvent::OrbitalDragged(id, daz, del) => {
            PlaygroundEvent::OrbitalDragged(*id, *daz, *del)
        }
        UiInteractionEvent::ColorPicked(id, lab) => PlaygroundEvent::ColorPicked(*id, *lab),
        UiInteractionEvent::SpringDragged(id, k, d) => PlaygroundEvent::SpringDragged(*id, *k, *d),
        UiInteractionEvent::TuiFilterSelected(_, lvl) => PlaygroundEvent::TuiFilterChanged(*lvl),
        UiInteractionEvent::TuiSearchChanged(_, q) => PlaygroundEvent::TuiSearchChanged(q.clone()),
        _ => PlaygroundEvent::Tick,
    }
}

fn to_playground_event(ev: &UiInteractionEvent) -> PlaygroundEvent {
    match ev {
        UiInteractionEvent::Hovered(id) => PlaygroundEvent::HoverChanged(Some(*id)),
        UiInteractionEvent::PointerDown(id) => PlaygroundEvent::PointerDown(*id),
        UiInteractionEvent::PointerUp(id) => PlaygroundEvent::PointerUp(*id),
        UiInteractionEvent::Clicked(id, key) => PlaygroundEvent::Clicked(*id, *key),
        UiInteractionEvent::SliderDragged(id, _, val) => PlaygroundEvent::SliderSet(*id, *val),
        UiInteractionEvent::Scrolled(id, key, delta) => {
            PlaygroundEvent::Scrolled(*id, *key, *delta)
        }
        other => to_editor_or_tui_event(other),
    }
}

const fn should_log_event(ev: &UiInteractionEvent) -> bool {
    !matches!(
        ev,
        UiInteractionEvent::Hovered(_)
            | UiInteractionEvent::PointerDown(_)
            | UiInteractionEvent::PointerUp(_)
    )
}

fn dispatch_non_page_events(session: &mut StorybookSession, events: &[UiInteractionEvent]) {
    let any_hover = events
        .iter()
        .any(|e| matches!(e, UiInteractionEvent::Hovered(_)));
    if !any_hover && session.playground.hovered.is_some() {
        session.playground = reduce_storybook(
            &session.playground,
            PlaygroundEvent::HoverChanged(None),
            0.0,
        );
    }
    let any_down = events
        .iter()
        .any(|e| matches!(e, UiInteractionEvent::PointerDown(_)));
    if !any_down && let Some(prev) = session.playground.pressed {
        session.playground =
            reduce_storybook(&session.playground, PlaygroundEvent::PointerUp(prev), 0.0);
    }
    for ev in events {
        let prev_theme = session.playground.theme_mode();
        session.playground = reduce_storybook(&session.playground, to_playground_event(ev), 0.0);
        let next_theme = session.playground.theme_mode();
        if next_theme != prev_theme {
            session.theme_mode = next_theme;
        }
        if should_log_event(ev) {
            let summary = session.playground.last_event_summary.clone();
            session.push_log(summary);
        }
    }
}

/// Applies captured interactive events to `session`.
pub fn dispatch_storybook_events(session: &mut StorybookSession, events: &[UiInteractionEvent]) {
    if session.selected_story_id.starts_with("pages/") {
        if let Some(route) = route_for_story(session.selected_story_id) {
            session.store.navigate(route);
        }
        let fx = dispatch_studio_ui_events(&mut session.store, events);
        tracing::trace!(effects = fx.len(), "storybook_studio_events");
        sync_fixture_from_store(session);
        for ev in events {
            if should_log_event(ev) {
                let pe = to_playground_event(ev);
                let next = reduce_storybook(&session.playground, pe, 0.0);
                session.playground.last_event_summary = next.last_event_summary;
                let summary = session.playground.last_event_summary.clone();
                session.push_log(summary);
            }
        }
        return;
    }
    dispatch_non_page_events(session, events);
}

#[cfg(test)]
mod tests {
    use vstrem_adapters::ui_painter::{UiInteractionEvent, UiLocale};
    use vstrem_domain::ThemeMode;
    use vstrem_i18n::{I18nKey, PageI18nKey};
    use vstrem_ui_layout::WidgetId;

    use super::{StorybookSession, dispatch_storybook_events};

    #[test]
    fn dispatch_handles_staging_and_live_playground_events() -> Result<(), String> {
        let mut s = StorybookSession::new(ThemeMode::SolarizedDark, UiLocale::FrFr, true, None)?;
        s.selected_story_id = "pages/screen-05-avatar-spring-bones";
        dispatch_storybook_events(
            &mut s,
            &[UiInteractionEvent::Clicked(
                WidgetId(5509),
                I18nKey::Page(PageI18nKey::SpringAffectedByWind),
            )],
        );
        assert_eq!(s.store.staged_diff_count(), 1);
        assert_eq!(s.playground.fixture.staged_diff_count, 1);

        dispatch_storybook_events(
            &mut s,
            &[UiInteractionEvent::Clicked(
                WidgetId(5021),
                I18nKey::StagingDiscardDraft,
            )],
        );
        assert_eq!(s.store.staged_diff_count(), 0);

        // Non-page interactive switch toggle activates M3E spring.
        s.selected_story_id = "atoms/icon-switch-comparator";
        dispatch_storybook_events(
            &mut s,
            &[UiInteractionEvent::Clicked(
                WidgetId(1202),
                I18nKey::AtomSwitchRole,
            )],
        );
        assert!(s.playground.fixture.switch_checked);
        assert_eq!(s.playground.active_spring_count(), 1);
        Ok(())
    }
}
