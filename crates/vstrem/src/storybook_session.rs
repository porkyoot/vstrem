//! Mutable interactive Storybook session state decoupled from `PipeWire`, OSC, and `.vrm` files.

use vstrem_adapters::ui_painter::{FluentLocalizer, UiInteractionEvent, UiLocale};
use vstrem_domain::ThemeMode;
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::InteractionState;
use vstrem_ui_layout::storybook::{StoryDescriptor, StoryFixtureState, StoryPreset, StoryRegistry};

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
    /// Mutable deterministic fixture state (reacts to scroll-wheel / clicks / wave tick).
    pub fixture: StoryFixtureState,
    /// Optional forced interaction state override.
    pub forced_state: Option<InteractionState>,
    /// Whether X-Ray `taffy` boxes and `< 56px` red error frames are drawn.
    pub xray_enabled: bool,
    /// Active Solarized theme mode.
    pub theme_mode: ThemeMode,
    /// Active Fluent UI locale.
    pub locale: UiLocale,
    /// Cached Fluent localizer for `locale`.
    pub localizer: FluentLocalizer,
    /// Deterministic phase angle (radians) for `OscCalibrationWave`.
    pub wave_phase: f32,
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
        let fixture = StoryFixtureState::from_preset(preset, &palettes, &dims);
        Ok(Self {
            palettes,
            dims,
            selected_story_id,
            preset,
            fixture,
            forced_state: None,
            xray_enabled,
            theme_mode,
            locale,
            localizer: FluentLocalizer::load(locale),
            wave_phase: 0.65,
            event_log: Vec::new(),
        })
    }

    /// Advances the deterministic OSC calibration wave phase by `dt_s` seconds.
    pub fn advance_wave(&mut self, dt_s: f32) {
        if self.preset == StoryPreset::OscCalibrationWave {
            self.wave_phase = dt_s.mul_add(1.8, self.wave_phase) % std::f32::consts::TAU;
            self.fixture = self.fixture.with_wave_phase(self.wave_phase);
        }
    }

    /// Switches preset and resets fixture state deterministically.
    pub fn set_preset(&mut self, preset: StoryPreset) {
        self.preset = preset;
        self.fixture = StoryFixtureState::from_preset(preset, &self.palettes, &self.dims);
        self.push_log(format!("preset -> {}", preset.slug()));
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

    /// Applies captured interactive clicks and scroll-wheel deltas to the active fixture.
    pub fn handle_events(&mut self, events: &[UiInteractionEvent]) {
        for ev in events {
            match *ev {
                UiInteractionEvent::Clicked(id, key) => {
                    if id.0 == 1203 || id.0 == 2004 {
                        self.fixture.toggle_comparator();
                    } else if id.0 == 1202 {
                        self.fixture.switch_checked = !self.fixture.switch_checked;
                    }
                    self.push_log(format!("click #{} ({})", id.0, key.ftl_id()));
                }
                UiInteractionEvent::Scrolled(id, delta) => {
                    self.fixture.apply_scroll_delta(delta);
                    self.push_log(format!("scroll #{} ({delta:+.3})", id.0));
                }
                UiInteractionEvent::ColorPicked(id, lab) => {
                    self.fixture.staged_color = lab;
                    self.push_log(format!(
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
}

#[cfg(test)]
mod tests {
    use vstrem_adapters::ui_painter::{UiInteractionEvent, UiLocale};
    use vstrem_domain::{I18nKey, ThemeMode};
    use vstrem_ui_layout::WidgetId;
    use vstrem_ui_layout::storybook::StoryPreset;

    use super::StorybookSession;

    #[test]
    fn session_handles_wave_presets_locale_and_events() -> Result<(), String> {
        let mut s = StorybookSession::new(ThemeMode::SolarizedDark, UiLocale::FrFr, true, None)?;
        let before = s.wave_phase;
        s.advance_wave(0.2);
        assert!(s.wave_phase > before);
        s.set_locale(UiLocale::EnUs);
        assert_eq!(s.locale, UiLocale::EnUs);
        s.handle_events(&[
            UiInteractionEvent::Clicked(WidgetId(1203), I18nKey::ComparatorGreaterEqual),
            UiInteractionEvent::Scrolled(WidgetId(2004), 0.05),
        ]);
        assert_eq!(s.event_log.len(), 2);
        s.set_preset(StoryPreset::CleanIdle);
        assert_eq!(s.fixture.staged_diff_count, 0);
        Ok(())
    }
}
