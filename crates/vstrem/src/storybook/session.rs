//! Mutable interactive Storybook session state backed by `StorybookPlaygroundState` & `BroadcastStore`.

use std::collections::BTreeMap;

use vstrem_adapters::ui_painter::{FluentLocalizer, UiLocale};
use vstrem_core::BroadcastStore;
use vstrem_domain::{AppState, StudioRoute, ThemeMode};
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::storybook::{
    InteractionMode, PlaygroundEvent, StoryDescriptor, StoryPreset, StoryRegistry,
    StorybookPlaygroundState, project_playground_layout, reduce_storybook,
};
use vstrem_ui_layout::{InteractionState, LayoutNode, WidgetId};

use crate::storybook_routes::route_for_story;

const MAX_LOG_ENTRIES: usize = 24;

/// Mutable interactive session driving both the live Storybook window and PNG snapshot exporter.
pub struct StorybookSession {
    /// Embedded CIELAB Solarized palettes.
    pub palettes: PaletteTokens,
    /// Embedded M3E dimensions.
    pub dims: M3eDimensions,
    /// Active story ID from [`StoryRegistry`].
    pub selected_story_id: &'static str,
    /// Active fixture preset.
    pub preset: StoryPreset,
    /// Safe-Stream Staging store (`live` vs `staged`) backing Pages Sandbox interactions.
    pub store: BroadcastStore<AppState>,
    /// Pure interactive playground state (live springs, wave, hover/press, per-widget state).
    pub playground: StorybookPlaygroundState,
    /// Whether X-Ray `taffy` boxes and `< 56px` red error frames are drawn.
    pub xray_enabled: bool,
    /// Active Solarized theme mode.
    pub theme_mode: ThemeMode,
    /// Active Fluent UI locale.
    pub locale: UiLocale,
    /// Cached Fluent localizer for `locale`.
    pub localizer: FluentLocalizer,
    /// Whether full-screen 14-screen `--app-sandbox` mode is active (hides Storybook sidebars).
    pub app_sandbox: bool,
    /// Recent UI interaction event log entries.
    pub event_log: Vec<String>,
}

impl StorybookSession {
    /// Creates a new [`StorybookSession`] from initial theme, locale, X-Ray flag, and optional filter.
    ///
    /// # Errors
    ///
    /// Returns an error string if embedded tokens fail to load.
    pub fn new(
        theme_mode: ThemeMode,
        locale: UiLocale,
        xray_enabled: bool,
        filter: Option<&str>,
    ) -> Result<Self, String> {
        let palettes = PaletteTokens::embedded().map_err(|e| e.to_string())?;
        let dims = M3eDimensions::embedded().map_err(|e| e.to_string())?;
        let selected_story_id = StoryRegistry::filter(filter)
            .first()
            .map_or("foundations/tokens-and-typography", |s| s.id);
        let preset = StoryPreset::OscCalibrationWave;
        let mut playground = StorybookPlaygroundState::from_preset(preset, &palettes, &dims);
        playground.fixture.shell.theme_mode = theme_mode;
        let mut store = BroadcastStore::new(AppState::default());
        if let Some(route) = route_for_story(selected_story_id) {
            store.navigate(route);
        }
        Ok(Self {
            palettes,
            dims,
            selected_story_id,
            preset,
            store,
            playground,
            xray_enabled,
            theme_mode,
            locale,
            localizer: FluentLocalizer::load(locale),
            app_sandbox: false,
            event_log: Vec::new(),
        })
    }

    /// Enables or disables full-screen 14-screen `--app-sandbox` mode.
    pub fn set_app_sandbox(&mut self, enabled: bool) {
        self.app_sandbox = enabled;
        if enabled && !self.selected_story_id.starts_with("pages/") {
            self.selected_story_id = "pages/screen-01-live-studio";
            self.store.navigate(StudioRoute::LiveStudio);
            self.playground.fixture.shell = *self.store.shell();
        }
    }

    /// Advances active M3E springs and optional live calibration wave by `dt_s` seconds.
    pub fn advance_frame(&mut self, dt_s: f32) {
        self.playground = reduce_storybook(&self.playground, PlaygroundEvent::Tick, dt_s * 1000.0);
    }

    /// Returns `true` when the Storybook window needs continuous redraws (active springs or wave).
    #[must_use]
    pub fn needs_redraw(&self) -> bool {
        self.playground.needs_continuous_redraw()
    }

    /// Builds the active story layout tree with live playground projections applied.
    #[must_use]
    pub fn build_active_layout(&self) -> LayoutNode {
        let root = self
            .current_story()
            .build(&self.playground.fixture, self.playground.forced_state());
        project_playground_layout(root, &self.playground)
    }

    /// Switches preset and resets playground state deterministically.
    pub fn set_preset(&mut self, preset: StoryPreset) {
        self.preset = preset;
        self.playground = StorybookPlaygroundState::from_preset(preset, &self.palettes, &self.dims);
        self.playground.set_theme_mode(self.theme_mode);
        self.push_log(format!("preset -> {}", preset.slug()));
    }

    /// Sets interactive vs forced state mode.
    pub fn set_forced_state(&mut self, forced: Option<InteractionState>) {
        let mode = forced.map_or(
            InteractionMode::LiveInteractive,
            InteractionMode::ForcedState,
        );
        self.playground = reduce_storybook(
            &self.playground,
            PlaygroundEvent::SetInteractionMode(mode),
            0.0,
        );
    }

    /// Switches UI locale and reloads the Fluent localizer.
    pub fn set_locale(&mut self, locale: UiLocale) {
        self.locale = locale;
        self.localizer = FluentLocalizer::load(locale);
    }

    /// Returns the currently selected [`StoryDescriptor`].
    #[must_use]
    pub fn current_story(&self) -> &'static StoryDescriptor {
        StoryRegistry::find(self.selected_story_id).unwrap_or(&StoryRegistry::all()[0])
    }

    /// Appends a bounded entry to the live UI event log.
    pub fn push_log(&mut self, line: String) {
        if self.event_log.len() >= MAX_LOG_ENTRIES {
            self.event_log.remove(0);
        }
        self.event_log.push(line);
    }
}

/// Builds a map of live spring thumb positions (`0.0..=1.0`) for `UnambiguousSwitch` widgets.
#[must_use]
pub fn switch_progress_map(playground: &StorybookPlaygroundState) -> BTreeMap<WidgetId, f32> {
    playground
        .switch_springs
        .iter()
        .map(|(&id, s)| (id, s.value().clamp(0.0, 1.0)))
        .collect()
}

#[cfg(test)]
mod tests {
    use vstrem_adapters::ui_painter::UiLocale;
    use vstrem_domain::ThemeMode;
    use vstrem_ui_layout::storybook::StoryPreset;

    use super::StorybookSession;

    #[test]
    fn session_handles_frame_tick_and_presets() -> Result<(), String> {
        let mut s = StorybookSession::new(ThemeMode::SolarizedDark, UiLocale::FrFr, true, None)?;
        let before = s.playground.wave_phase;
        s.advance_frame(0.2);
        assert!(s.playground.wave_phase > before);
        assert!(s.needs_redraw());
        s.set_locale(UiLocale::EnUs);
        assert_eq!(s.locale, UiLocale::EnUs);
        s.set_preset(StoryPreset::CleanIdle);
        assert_eq!(s.playground.fixture.staged_diff_count, 0);
        assert!(!s.needs_redraw());
        Ok(())
    }
}
