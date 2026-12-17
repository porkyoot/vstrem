//! Event dispatch and `BroadcastStore<AppState>` synchronization for `StorybookSession`.

use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_i18n::I18nKey;

use crate::storybook_routes::{route_for_story, story_for_route};
use crate::storybook_session::StorybookSession;
use crate::studio_events::dispatch_studio_ui_events;

fn sync_fixture_from_store(session: &mut StorybookSession) {
    session.fixture.shell = *session.store.shell();
    session.theme_mode = session.store.shell().theme_mode;
    if let Some(sid) = story_for_route(session.store.shell().route)
        && session.selected_story_id.starts_with("pages/")
    {
        session.selected_story_id = sid;
    }
    if session.selected_story_id.starts_with("pages/") {
        session.fixture.staged_diff_count = session.store.staged_diff_count();
        let wind = session.store.staged().wind;
        session.fixture.switch_checked = wind.enabled;
        session.fixture.slider_value = wind.spring_stiffness_scale;
        session.fixture.system = session.store.staged().system;
        session.fixture.mtoon = session.store.staged().mtoon;
        let lighting = &session.store.staged().lighting;
        session.fixture.staged_color = lighting.key_light.color;
    }
}

fn handle_non_page_event(session: &mut StorybookSession, ev: UiInteractionEvent) {
    match ev {
        UiInteractionEvent::Clicked(id, key) => {
            if key == I18nKey::ShellThemeToggle {
                session.theme_mode = session.theme_mode.toggle();
            } else if id.0 == 1203 || id.0 == 2004 {
                session.fixture.toggle_comparator();
            } else if id.0 == 1202 {
                session.fixture.switch_checked = !session.fixture.switch_checked;
            }
            session.push_log(format!("click #{} ({})", id.0, key.ftl_id()));
        }
        UiInteractionEvent::Scrolled(id, _key, delta) => {
            session.fixture.apply_scroll_delta(delta);
            session.push_log(format!("scroll #{} ({delta:+.3})", id.0));
        }
        UiInteractionEvent::ColorPicked(id, lab) => {
            session.fixture.staged_color = lab;
            session.push_log(format!(
                "color #{} L*{:.0} a*{:.0} b*{:.0}",
                id.0,
                lab.l(),
                lab.a(),
                lab.b()
            ));
        }
    }
}

fn log_page_event(session: &mut StorybookSession, ev: UiInteractionEvent) {
    match ev {
        UiInteractionEvent::Clicked(id, key) => {
            session.push_log(format!("click #{} ({})", id.0, key.ftl_id()));
        }
        UiInteractionEvent::Scrolled(id, key, delta) => {
            session.push_log(format!("scroll #{} {} ({delta:+.3})", id.0, key.ftl_id()));
        }
        UiInteractionEvent::ColorPicked(id, lab) => {
            session.fixture.staged_color = lab;
            session.push_log(format!(
                "color #{} L*{:.0} a*{:.0} b*{:.0}",
                id.0,
                lab.l(),
                lab.a(),
                lab.b()
            ));
        }
    }
}

/// Applies captured interactive clicks, scrolls, and color picks to `session`.
pub fn dispatch_storybook_events(session: &mut StorybookSession, events: &[UiInteractionEvent]) {
    if session.selected_story_id.starts_with("pages/") {
        if let Some(route) = route_for_story(session.selected_story_id) {
            session.store.navigate(route);
        }
        let fx = dispatch_studio_ui_events(&mut session.store, events);
        tracing::trace!(effects = fx.len(), "storybook_studio_events");
        sync_fixture_from_store(session);
        for &ev in events {
            log_page_event(session, ev);
        }
        return;
    }
    for &ev in events {
        handle_non_page_event(session, ev);
    }
}

#[cfg(test)]
mod tests {
    use vstrem_adapters::ui_painter::{UiInteractionEvent, UiLocale};
    use vstrem_domain::ThemeMode;
    use vstrem_i18n::{I18nKey, PageI18nKey};
    use vstrem_ui_layout::WidgetId;

    use super::dispatch_storybook_events;
    use crate::storybook_session::StorybookSession;

    #[test]
    fn dispatch_handles_staging_discard_and_commit_in_pages_sandbox() -> Result<(), String> {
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
        assert_eq!(s.fixture.staged_diff_count, 1);

        dispatch_storybook_events(
            &mut s,
            &[UiInteractionEvent::Clicked(
                WidgetId(5021),
                I18nKey::StagingDiscardDraft,
            )],
        );
        assert_eq!(s.store.staged_diff_count(), 0);

        dispatch_storybook_events(
            &mut s,
            &[UiInteractionEvent::Scrolled(
                WidgetId(5506),
                I18nKey::Page(PageI18nKey::SpringStiffness),
                -0.2,
            )],
        );
        assert_eq!(s.store.staged_diff_count(), 1);
        dispatch_storybook_events(
            &mut s,
            &[UiInteractionEvent::Clicked(
                WidgetId(5021),
                I18nKey::StagingCommitToLive,
            )],
        );
        assert_eq!(s.store.staged_diff_count(), 0);
        Ok(())
    }
}
