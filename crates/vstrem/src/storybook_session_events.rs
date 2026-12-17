//! Event dispatch and `BroadcastStore<AppState>` synchronization for `StorybookSession`.

use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_core::BroadcastStore;
use vstrem_domain::{AppState, ShaderPipelineMode, StagingAction, UnitFloat, VramTextureCap};
use vstrem_i18n::{AmbianceI18nKey, I18nKey, SystemI18nKey};
use vstrem_ui_layout::WidgetId;

use crate::storybook_routes::{next_route_for_key, route_for_story, story_for_route};
use crate::storybook_session::StorybookSession;

fn sync_fixture_from_store(session: &mut StorybookSession) {
    session.fixture.shell = *session.store.shell();
    if session.selected_story_id.starts_with("pages/") {
        session.fixture.staged_diff_count = session.store.staged_diff_count();
        let wind = session.store.staged().wind;
        session.fixture.switch_checked = wind.enabled;
        session.fixture.slider_value = wind.spring_stiffness_scale;
        session.fixture.system = session.store.staged().system;
    }
}

fn handle_shell_or_staging(store: &mut BroadcastStore<AppState>, key: I18nKey) -> bool {
    match key {
        I18nKey::StagingDiscardDraft => {
            let fx = store.apply_staging(StagingAction::DiscardDraft);
            tracing::trace!(effects = fx.len(), "storybook_discard_draft");
            true
        }
        I18nKey::StagingCommitToLive => {
            let fx = store.apply_staging(StagingAction::CommitToLive);
            tracing::trace!(effects = fx.len(), "storybook_commit_to_live");
            true
        }
        I18nKey::ShellVirtualCamera => {
            store.update_shell(|s| s.virtual_camera_enabled = !s.virtual_camera_enabled);
            true
        }
        I18nKey::ShellInspectorCollapse => {
            store.update_shell(|s| s.inspector_collapsed = !s.inspector_collapsed);
            true
        }
        _ => false,
    }
}

fn handle_system_key(session: &mut StorybookSession, sys: SystemI18nKey) -> bool {
    let fx = match sys {
        SystemI18nKey::Fps60 => session.store.apply_edit(|st| st.system.target_fps_cap = 60),
        SystemI18nKey::Fps90 => session.store.apply_edit(|st| st.system.target_fps_cap = 90),
        SystemI18nKey::Fps120 => session
            .store
            .apply_edit(|st| st.system.target_fps_cap = 120),
        SystemI18nKey::VramNative => session
            .store
            .apply_edit(|st| st.system.vram_cap = VramTextureCap::Native),
        SystemI18nKey::Vram2K => session
            .store
            .apply_edit(|st| st.system.vram_cap = VramTextureCap::Cap2K),
        SystemI18nKey::Vram4K => session
            .store
            .apply_edit(|st| st.system.vram_cap = VramTextureCap::Cap4K),
        SystemI18nKey::SafeguardAutoNormalizeTPose => session
            .store
            .apply_edit(|st| st.system.auto_normalize_tpose = !st.system.auto_normalize_tpose),
        SystemI18nKey::SafeguardStrictVrm1License => session
            .store
            .apply_edit(|st| st.system.strict_vrm1_license = !st.system.strict_vrm1_license),
        _ => return false,
    };
    tracing::trace!(effects = fx.len(), "storybook_system_staged_edit");
    true
}

fn handle_widget_fallback(session: &mut StorybookSession, id: WidgetId, key: I18nKey) {
    if let I18nKey::Ambiance(a) = key {
        match a {
            AmbianceI18nKey::ShaderPipelineMToon1 => {
                session.fixture.mtoon.pipeline = ShaderPipelineMode::MToon1;
            }
            AmbianceI18nKey::ShaderPipelineLilToon => {
                session.fixture.mtoon.pipeline = ShaderPipelineMode::LilToonStyle;
            }
            AmbianceI18nKey::ShaderPipelineUnlit => {
                session.fixture.mtoon.pipeline = ShaderPipelineMode::Unlit;
            }
            _ => {}
        }
    }
    if let I18nKey::System(sys) = key
        && handle_system_key(session, sys)
    {
        return;
    }
    if session.selected_story_id.starts_with("pages/") {
        let fx = session
            .store
            .apply_edit(|st| st.wind.enabled = !st.wind.enabled);
        tracing::trace!(effects = fx.len(), "storybook_staged_toggle");
        return;
    }
    if id.0 == 1203 || id.0 == 2004 {
        session.fixture.toggle_comparator();
    } else if id.0 == 1202 {
        session.fixture.switch_checked = !session.fixture.switch_checked;
    }
}

fn handle_click(session: &mut StorybookSession, id: WidgetId, key: I18nKey) {
    if let Some(route) = route_for_story(session.selected_story_id) {
        session.store.navigate(route);
    }
    if key == I18nKey::ShellThemeToggle {
        session.theme_mode = session.theme_mode.toggle();
        let mode = session.theme_mode;
        session.store.update_shell(|s| s.theme_mode = mode);
    } else if let Some(next_route) = next_route_for_key(key) {
        session.store.navigate(next_route);
        if let Some(sid) = story_for_route(next_route) {
            session.selected_story_id = sid;
        }
    } else if !handle_shell_or_staging(&mut session.store, key) {
        handle_widget_fallback(session, id, key);
    }
    sync_fixture_from_store(session);
    session.push_log(format!("click #{} ({})", id.0, key.ftl_id()));
}

fn handle_scroll(session: &mut StorybookSession, id: WidgetId, delta: f32) {
    session.fixture.apply_scroll_delta(delta);
    if session.selected_story_id.starts_with("pages/") {
        if let Some(route) = route_for_story(session.selected_story_id) {
            session.store.navigate(route);
        }
        let fx = session.store.apply_edit(|st| {
            let next = st.wind.spring_stiffness_scale.get() + delta;
            st.wind.spring_stiffness_scale = UnitFloat::clamped(next);
        });
        tracing::trace!(effects = fx.len(), "storybook_staged_scroll");
        sync_fixture_from_store(session);
    }
    session.push_log(format!("scroll #{} ({delta:+.3})", id.0));
}

/// Applies captured interactive clicks, scrolls, and color picks to `session`.
pub fn dispatch_storybook_events(session: &mut StorybookSession, events: &[UiInteractionEvent]) {
    for ev in events {
        match *ev {
            UiInteractionEvent::Clicked(id, key) => handle_click(session, id, key),
            UiInteractionEvent::Scrolled(id, delta) => handle_scroll(session, id, delta),
            UiInteractionEvent::ColorPicked(id, lab) => {
                session.fixture.staged_color = lab;
                if session.selected_story_id.starts_with("pages/") {
                    let fx = session
                        .store
                        .apply_edit(|st| st.lighting.ambient_color = lab);
                    tracing::trace!(effects = fx.len(), "storybook_staged_color");
                    sync_fixture_from_store(session);
                }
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
            &[UiInteractionEvent::Scrolled(WidgetId(5506), -0.2)],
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
