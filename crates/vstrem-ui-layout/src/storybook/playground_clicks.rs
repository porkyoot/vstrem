//! Click and toggle dispatch helpers for `reduce_storybook`.

use vstrem_domain::{
    AmbianceSubView, AvatarSubView, FaceSubView, PropsFxSubView, Spring1D, StudioRoute,
};
use vstrem_i18n::I18nKey;

use super::playground_state::StorybookPlaygroundState;
use crate::roles::WidgetId;

fn toggle_switch(state: &mut StorybookPlaygroundState, id: WidgetId) {
    if id.0 == 1222 {
        return;
    }
    let next = !state.switch_states.get(&id).copied().unwrap_or(false);
    state.switch_states.insert(id, next);
    if id.0 == 1202 {
        state.fixture.switch_checked = next;
    }
    let spec = state.fast_spring;
    let spring = state
        .switch_springs
        .entry(id)
        .or_insert_with(|| Spring1D::new(if next { 0.0 } else { 1.0 }, spec));
    spring.set_target(if next { 1.0 } else { 0.0 });
    state.last_event_summary = format!("SwitchToggled(#{}, {next})", id.0);
}

const fn route_for_nav_key(key: I18nKey) -> Option<StudioRoute> {
    match key {
        I18nKey::NavLive => Some(StudioRoute::LiveStudio),
        I18nKey::NavAvatar => Some(StudioRoute::Avatar(AvatarSubView::Library)),
        I18nKey::NavFace => Some(StudioRoute::Face(FaceSubView::CameraThresholds)),
        I18nKey::NavAmbiance => Some(StudioRoute::Ambiance(AmbianceSubView::Wind)),
        I18nKey::NavPropsFx => Some(StudioRoute::PropsFx(PropsFxSubView::PropsAnchors)),
        I18nKey::NavSystem => Some(StudioRoute::SystemTelemetryTui),
        _ => None,
    }
}

fn handle_shell_click(state: &mut StorybookPlaygroundState, key: I18nKey) -> bool {
    if let Some(r) = route_for_nav_key(key) {
        state.fixture.shell.route = r;
        state.last_event_summary = format!("NavSelected({})", key.ftl_id());
        return true;
    }
    let shell = &mut state.fixture.shell;
    match key {
        I18nKey::ShellVirtualCamera => {
            shell.virtual_camera_enabled = !shell.virtual_camera_enabled;
            let enabled = shell.virtual_camera_enabled;
            state.last_event_summary = format!("VirtualCam({enabled})");
            true
        }
        I18nKey::ShellInspectorCollapse => {
            shell.inspector_collapsed = !shell.inspector_collapsed;
            let collapsed = shell.inspector_collapsed;
            state.last_event_summary = format!("InspectorCollapsed({collapsed})");
            true
        }
        I18nKey::ShellThemeToggle => {
            shell.theme_mode = shell.theme_mode.toggle();
            "ThemeToggled".clone_into(&mut state.last_event_summary);
            true
        }
        _ => false,
    }
}

fn handle_atom_click(state: &mut StorybookPlaygroundState, id: WidgetId, key: I18nKey) -> bool {
    match id.0 {
        1202 | 1221 | 1222 | 2206 => {
            toggle_switch(state, id);
            true
        }
        1203 | 1207 => {
            state.fixture.toggle_comparator();
            state.last_event_summary = format!("ComparatorToggled(#{})", id.0);
            true
        }
        1311..=1313 => {
            let sel = !state.chip_selected.get(&id).copied().unwrap_or(false);
            state.chip_selected.insert(id, sel);
            state.badge_count = if id.0 == 1313 {
                0
            } else {
                (state.badge_count % 99) + 1
            };
            state.last_event_summary =
                format!("BadgeClicked(#{}, count={})", id.0, state.badge_count);
            true
        }
        1321..=1324 | 1331..=1334 => {
            let sel = !state.chip_selected.get(&id).copied().unwrap_or(false);
            state.chip_selected.insert(id, sel);
            state.last_event_summary = format!("Selected(#{}, {sel})", id.0);
            true
        }
        _ if key == I18nKey::ComparatorGreaterEqual || key == I18nKey::ComparatorLessEqual => {
            state.fixture.toggle_comparator();
            state.last_event_summary = format!("ComparatorToggled(#{})", id.0);
            true
        }
        _ => false,
    }
}

pub(super) fn handle_click(state: &mut StorybookPlaygroundState, id: WidgetId, key: I18nKey) {
    if key == I18nKey::StorybookSimulateEdit {
        state.fixture.staged_diff_count = state.fixture.staged_diff_count.saturating_add(1);
        state.last_event_summary = format!("StagedEdit(+1 => {})", state.fixture.staged_diff_count);
        return;
    }
    if id.0 == 2205 {
        if key == I18nKey::StagingCommitToLive {
            state.fixture.live_color = state.fixture.staged_color;
            "StagingCommitToLive".clone_into(&mut state.last_event_summary);
        } else {
            "StagingDiscardDraft".clone_into(&mut state.last_event_summary);
        }
        state.fixture.staged_diff_count = 0;
        return;
    }
    if (2101..=2133).contains(&id.0) {
        let idx = usize::try_from((id.0 % 10).saturating_sub(1))
            .unwrap_or(0)
            .min(2);
        state.fixture.selected_segment = idx;
        state.last_event_summary = format!("SegmentSelected(#{}, {idx})", id.0);
        return;
    }
    if (2201..=2204).contains(&id.0) {
        state.edit_target_tile = id;
        state.last_event_summary = format!("EditTarget(#{})", id.0);
        return;
    }
    if handle_atom_click(state, id, key) || (id.0 >= 3000 && handle_shell_click(state, key)) {
        return;
    }
    state.click_count = state.click_count.saturating_add(1);
    state.last_event_summary = format!(
        "Clicked(#{}, {}, n={})",
        id.0,
        key.ftl_id(),
        state.click_count
    );
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{NavDestination, ThemeMode, ThresholdComparator};
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::handle_click;
    use crate::roles::WidgetId;
    use crate::storybook::fixtures::StoryPreset;
    use crate::storybook::playground_state::StorybookPlaygroundState;

    #[test]
    fn dispatches_atom_molecule_and_shell_clicks() -> Result<(), vstrem_tokens::TokenError> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut s = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);

        // Disabled switch 1222 is ignored; 1202 toggles ON and starts spring.
        handle_click(&mut s, WidgetId(1222), I18nKey::AtomSwitchRole);
        assert_eq!(s.active_spring_count(), 0);
        handle_click(&mut s, WidgetId(1202), I18nKey::AtomSwitchRole);
        assert!(s.fixture.switch_checked);
        assert_eq!(s.active_spring_count(), 1);

        // Comparator, badges, chips, segments, tiles, staging bar, shell.
        handle_click(&mut s, WidgetId(1203), I18nKey::ComparatorGreaterEqual);
        assert_eq!(
            s.fixture.threshold_rule.comparator,
            ThresholdComparator::LessOrEqual
        );
        handle_click(&mut s, WidgetId(1311), I18nKey::NavLive);
        assert_eq!(s.badge_count, 11);
        handle_click(&mut s, WidgetId(1313), I18nKey::NavSystem);
        assert_eq!(s.badge_count, 0);
        handle_click(&mut s, WidgetId(1322), I18nKey::NavAmbiance);
        assert_eq!(s.chip_selected.get(&WidgetId(1322)), Some(&true));
        handle_click(&mut s, WidgetId(2103), I18nKey::NavFace);
        assert_eq!(s.fixture.selected_segment, 2);
        handle_click(&mut s, WidgetId(2201), I18nKey::ExpressionEditTarget);
        assert_eq!(s.edit_target_tile, WidgetId(2201));

        handle_click(&mut s, WidgetId(2207), I18nKey::StorybookSimulateEdit);
        assert_eq!(s.fixture.staged_diff_count, 1);
        handle_click(&mut s, WidgetId(2205), I18nKey::StagingDiscardDraft);
        assert_eq!(s.fixture.staged_diff_count, 0);
        handle_click(&mut s, WidgetId(2207), I18nKey::StorybookSimulateEdit);
        handle_click(&mut s, WidgetId(2205), I18nKey::StagingCommitToLive);
        assert_eq!(s.fixture.staged_diff_count, 0);
        assert_eq!(s.fixture.live_color, s.fixture.staged_color);

        handle_click(&mut s, WidgetId(3001), I18nKey::NavAmbiance);
        assert_eq!(
            s.fixture.shell.route.destination(),
            NavDestination::Ambiance
        );
        handle_click(&mut s, WidgetId(3001), I18nKey::ShellVirtualCamera);
        handle_click(&mut s, WidgetId(3001), I18nKey::ShellInspectorCollapse);
        assert!(s.fixture.shell.inspector_collapsed);
        handle_click(&mut s, WidgetId(3001), I18nKey::ShellThemeToggle);
        assert_eq!(s.fixture.shell.theme_mode, ThemeMode::SolarizedLight);

        handle_click(&mut s, WidgetId(1101), I18nKey::NavLive);
        assert_eq!(s.click_count, 1);
        Ok(())
    }
}
