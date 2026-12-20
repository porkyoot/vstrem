//! Pure interactive state model for the `vstrem storybook` live playground (ADR-0001).

use std::collections::BTreeMap;

use vstrem_domain::{SphericalDirection, Spring1D, UnitFloat};
use vstrem_i18n::I18nKey;
use vstrem_tokens::{LabColor, M3eDimensions, PaletteTokens, SpringSpec};

use super::fixtures::{StoryFixtureState, StoryPreset};
use crate::organisms_tui::TuiLogFilterLevel;
use crate::roles::{InteractionState, WidgetId};

/// Storybook interaction mode: live pointer/spring interaction vs static forced state inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InteractionMode {
    /// Live interactive playground (hover halo, press spring morph, drag, scroll-wheel).
    #[default]
    LiveInteractive,
    /// Forces every widget in the active story to a specific [`InteractionState`].
    ForcedState(InteractionState),
}

/// Pure UI event fed into [`super::playground_reduce::reduce_storybook`].
#[derive(Debug, Clone, PartialEq)]
pub enum PlaygroundEvent {
    /// Frame time step advancing active M3E springs and optional live sine wave.
    Tick,
    /// Pointer hover entered or left a widget (`None` when pointer leaves all widgets).
    HoverChanged(Option<WidgetId>),
    /// Primary pointer button pressed on `WidgetId`.
    PointerDown(WidgetId),
    /// Primary pointer button released from `WidgetId`.
    PointerUp(WidgetId),
    /// Click completed on `WidgetId` with its semantic [`I18nKey`].
    Clicked(WidgetId, I18nKey),
    /// Direct normalized `[0.0, 1.0]` drag on a slider or threshold track.
    SliderSet(WidgetId, f32),
    /// Relative stepper or scroll-wheel delta applied to `WidgetId`.
    Scrolled(WidgetId, I18nKey, f32),
    /// Discrete notch index selected on `DiscreteNotchedIcon`.
    NotchSelected(WidgetId, usize),
    /// 2D pointer drag delta `(d_azimuth_rad, d_elevation_rad)` on an `OrbitalDirectionSphere`.
    OrbitalDragged(WidgetId, f32, f32),
    /// CIELAB color picked on `CielabRadialColorPicker`.
    ColorPicked(WidgetId, LabColor),
    /// Spring curve handle drag updating `(stiffness, damping_ratio)`.
    SpringDragged(WidgetId, f32, f32),
    /// TUI log level filter chip clicked.
    TuiFilterChanged(TuiLogFilterLevel),
    /// TUI regex search query edited.
    TuiSearchChanged(String),
    /// Switches between [`InteractionMode::LiveInteractive`] and [`InteractionMode::ForcedState`].
    SetInteractionMode(InteractionMode),
    /// Toggles the live sinusoidal calibration wave on/off.
    ToggleLiveWave,
    /// Increments the staged draft counter by `+1` for `StagingCommitBar` testing.
    SimulateStagedEdit,
}

/// Pure deterministic state for the interactive Storybook playground.
#[derive(Debug, Clone, PartialEq)]
pub struct StorybookPlaygroundState {
    /// Underlying deterministic fixture snapshot.
    pub fixture: StoryFixtureState,
    /// Active interaction mode (`LiveInteractive` by default).
    pub mode: InteractionMode,
    /// Whether the sinusoidal live wave advances on `Tick`.
    pub live_wave_enabled: bool,
    /// Deterministic wave phase angle in radians.
    pub wave_phase: f32,
    /// Currently hovered widget in `LiveInteractive` mode.
    pub hovered: Option<WidgetId>,
    /// Currently pressed (held down) widget in `LiveInteractive` mode.
    pub pressed: Option<WidgetId>,
    /// Active M3E fast spatial springs for press shape morphing (`0.0 = pill`, `1.0 = 14px`).
    pub morph_springs: BTreeMap<WidgetId, Spring1D>,
    /// Active M3E fast spatial springs for `UnambiguousSwitch` thumb (`0.0 = OFF`, `1.0 = ON`).
    pub switch_springs: BTreeMap<WidgetId, Spring1D>,
    /// Per-switch checked overrides keyed by `WidgetId`.
    pub switch_states: BTreeMap<WidgetId, bool>,
    /// Per-chip / badge / thumbnail selection overrides keyed by `WidgetId`.
    pub chip_selected: BTreeMap<WidgetId, bool>,
    /// Per-slider normalized value overrides keyed by `WidgetId`.
    pub slider_values: BTreeMap<WidgetId, UnitFloat>,
    /// Test badge counter incremented/reset on badge clicks.
    pub badge_count: u16,
    /// Active edit target tile in `molecules/expression-and-staging`.
    pub edit_target_tile: WidgetId,
    /// Independent direction for the second Mini `OrbitalDirectionSphere` (`WidgetId(3113)`).
    pub secondary_orbital: SphericalDirection,
    /// Active TUI log level filter in `organisms/shell-and-tui`.
    pub tui_filter: TuiLogFilterLevel,
    /// Active TUI search query in `organisms/shell-and-tui`.
    pub tui_search: String,
    /// Total interactive button clicks recorded in this session.
    pub click_count: u32,
    /// Compact monospace telemetry summary of the last processed event.
    pub last_event_summary: String,
    /// M3E `spatial_spring_fast` specification from `tokens/dimensions.toml`.
    pub fast_spring: SpringSpec,
}

impl StorybookPlaygroundState {
    /// Initializes a live interactive playground from a [`StoryPreset`].
    #[must_use]
    pub fn from_preset(
        preset: StoryPreset,
        palettes: &PaletteTokens,
        dims: &M3eDimensions,
    ) -> Self {
        let fixture = StoryFixtureState::from_preset(preset, palettes, dims);
        let fast_spring = dims.springs.spatial_spring_fast;
        let mut switch_states = BTreeMap::new();
        switch_states.insert(WidgetId(1202), false);
        switch_states.insert(WidgetId(1221), true);
        switch_states.insert(WidgetId(2206), true);

        let mut switch_springs = BTreeMap::new();
        for (&id, &checked) in &switch_states {
            let init = if checked { 1.0 } else { 0.0 };
            switch_springs.insert(id, Spring1D::new(init, fast_spring));
        }

        let mut chip_selected = BTreeMap::new();
        chip_selected.insert(WidgetId(1311), true);
        chip_selected.insert(WidgetId(1321), true);
        chip_selected.insert(WidgetId(1332), true);
        chip_selected.insert(WidgetId(1334), true);

        let mut slider_values = BTreeMap::new();
        slider_values.insert(WidgetId(1231), UnitFloat::clamped(0.65));
        slider_values.insert(WidgetId(1232), UnitFloat::clamped(0.35));

        Self {
            fixture,
            mode: InteractionMode::LiveInteractive,
            live_wave_enabled: preset == StoryPreset::OscCalibrationWave,
            wave_phase: 0.65,
            hovered: None,
            pressed: None,
            morph_springs: BTreeMap::new(),
            switch_springs,
            switch_states,
            chip_selected,
            slider_values,
            badge_count: 10,
            edit_target_tile: WidgetId(2203),
            secondary_orbital: SphericalDirection::new(-0.65, 0.55),
            tui_filter: TuiLogFilterLevel::All,
            tui_search: String::new(),
            click_count: 0,
            last_event_summary: "Ready".to_owned(),
            fast_spring,
        }
    }

    /// Returns the number of currently unsettled M3E springs.
    #[must_use]
    pub fn active_spring_count(&self) -> usize {
        self.morph_springs
            .values()
            .chain(self.switch_springs.values())
            .filter(|s| !s.is_settled())
            .count()
    }

    /// Returns `true` when the Storybook window should request another redraw frame.
    #[must_use]
    pub fn needs_continuous_redraw(&self) -> bool {
        self.live_wave_enabled || self.active_spring_count() > 0
    }

    /// Returns the optional forced state when [`InteractionMode::ForcedState`] is active.
    #[must_use]
    pub const fn forced_state(&self) -> Option<InteractionState> {
        match self.mode {
            InteractionMode::LiveInteractive => None,
            InteractionMode::ForcedState(st) => Some(st),
        }
    }

    /// Returns the live spring press-morph factor (`0.0 = pill`, `1.0 = 14px`) for `id`.
    #[must_use]
    pub fn morph_progress(&self, id: WidgetId) -> f32 {
        self.morph_springs
            .get(&id)
            .map_or(0.0, |s| s.value().clamp(0.0, 1.25))
    }

    /// Returns the live spring thumb animation factor (`0.0 = OFF`, `1.0 = ON`) for `id`.
    #[must_use]
    pub fn switch_progress(&self, id: WidgetId, checked: bool) -> f32 {
        self.switch_springs
            .get(&id)
            .map_or(if checked { 1.0 } else { 0.0 }, |s| {
                s.value().clamp(0.0, 1.0)
            })
    }

    /// Returns the active shell [`vstrem_domain::ThemeMode`].
    #[must_use]
    pub const fn theme_mode(&self) -> vstrem_domain::ThemeMode {
        self.fixture.shell.theme_mode
    }

    /// Sets the active shell [`vstrem_domain::ThemeMode`].
    pub const fn set_theme_mode(&mut self, mode: vstrem_domain::ThemeMode) {
        self.fixture.shell.theme_mode = mode;
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{InteractionMode, StorybookPlaygroundState};
    use crate::roles::{InteractionState, WidgetId};
    use crate::storybook::fixtures::StoryPreset;

    #[test]
    fn initializes_live_interactive_mode_with_settled_springs()
    -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let idle = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);
        assert_eq!(idle.mode, InteractionMode::LiveInteractive);
        assert_eq!(idle.forced_state(), None);
        assert!(!idle.live_wave_enabled);
        assert_eq!(idle.active_spring_count(), 0);
        assert!(!idle.needs_continuous_redraw());
        assert!((idle.morph_progress(WidgetId(1101))).abs() < f32::EPSILON);
        assert!((idle.switch_progress(WidgetId(1202), false)).abs() < f32::EPSILON);
        assert!((idle.switch_progress(WidgetId(1221), true) - 1.0).abs() < f32::EPSILON);
        assert!((idle.switch_progress(WidgetId(9999), true) - 1.0).abs() < f32::EPSILON);
        assert!((idle.switch_progress(WidgetId(9999), false)).abs() < f32::EPSILON);

        let mut osc =
            StorybookPlaygroundState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);
        assert!(osc.secondary_orbital.azimuth_rad < 0.0);
        assert!(osc.live_wave_enabled);
        assert!(osc.needs_continuous_redraw());
        osc.mode = InteractionMode::ForcedState(InteractionState::Pressed);
        assert_eq!(osc.forced_state(), Some(InteractionState::Pressed));
        osc.set_theme_mode(vstrem_domain::ThemeMode::SolarizedLight);
        assert_eq!(osc.theme_mode(), vstrem_domain::ThemeMode::SolarizedLight);
        Ok(())
    }
}
