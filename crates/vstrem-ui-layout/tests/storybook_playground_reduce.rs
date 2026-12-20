//! Integration tests verifying exact wave, scroll, orbital, spring, and TUI reducer invariants.

use vstrem_domain::ThemeMode;
use vstrem_i18n::I18nKey;
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::storybook::{
    InteractionMode, PlaygroundEvent, StoryPreset, StorybookPlaygroundState, reduce_storybook,
};
use vstrem_ui_layout::{InteractionState, TuiLogFilterLevel, WidgetId};

#[test]
fn reducer_verifies_exact_wave_scroll_and_orbital_arithmetic()
-> Result<(), vstrem_tokens::TokenError> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);

    let ticked = reduce_storybook(&s, PlaygroundEvent::Tick, 16.0);
    assert!((ticked.wave_phase - 0.016_f32.mul_add(1.8, s.wave_phase)).abs() < 1e-4);
    assert_eq!(
        reduce_storybook(&s, PlaygroundEvent::Tick, 0.0).wave_phase,
        s.wave_phase
    );
    s.wave_phase = 6.2;
    assert!(reduce_storybook(&s, PlaygroundEvent::Tick, 50.0).wave_phase < 0.2);
    s.live_wave_enabled = false;
    assert_eq!(
        reduce_storybook(&s, PlaygroundEvent::Tick, 16.0).wave_phase,
        s.wave_phase
    );

    s = reduce_storybook(
        &s,
        PlaygroundEvent::Scrolled(WidgetId(2001), I18nKey::SliderValueRole, 0.1),
        0.0,
    );
    assert!((s.fixture.slider_value.get() - 0.72).abs() < 1e-4);

    let az0 = s.fixture.orbital_direction.azimuth_rad;
    let el0 = s.fixture.orbital_direction.elevation_rad;
    s = reduce_storybook(
        &s,
        PlaygroundEvent::OrbitalDragged(WidgetId(3101), 0.5, 0.2),
        0.0,
    );
    assert!((s.fixture.orbital_direction.azimuth_rad - (az0 + 0.5)).abs() < 1e-4);
    assert!((s.fixture.orbital_direction.elevation_rad - (el0 + 0.2)).abs() < 1e-4);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::OrbitalDragged(WidgetId(3101), 3.0, 0.0),
        0.0,
    );
    assert!(s.fixture.orbital_direction.azimuth_rad < 0.0);
    let el2 = s.secondary_orbital.elevation_rad;
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Scrolled(WidgetId(3113), I18nKey::OrbitalSphereRole, -0.1),
        0.0,
    );
    assert!((s.secondary_orbital.elevation_rad - (el2 - 0.2)).abs() < 1e-4);
    Ok(())
}

#[test]
fn reducer_verifies_spring_guards_tui_names_and_mode_summaries()
-> Result<(), vstrem_tokens::TokenError> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);

    s = reduce_storybook(
        &s,
        PlaygroundEvent::SpringDragged(WidgetId(3103), 500.0, 1.0),
        0.0,
    );
    assert!(!s.fixture.spring.allow_overshoot);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::SpringDragged(WidgetId(3103), 400.0, 0.8),
        0.0,
    );
    assert!(s.fixture.spring.allow_overshoot);
    let snap = s.clone();
    assert_eq!(
        reduce_storybook(
            &s,
            PlaygroundEvent::SpringDragged(WidgetId(3103), f32::NAN, 0.8),
            0.0,
        ),
        snap
    );
    assert_eq!(
        reduce_storybook(
            &s,
            PlaygroundEvent::SpringDragged(WidgetId(3103), 400.0, f32::NAN),
            0.0,
        ),
        snap
    );
    Ok(())
}

#[test]
fn reducer_formats_tui_levels_modes_and_theme_state() -> Result<(), vstrem_tokens::TokenError> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);

    for (lvl, name) in [
        (TuiLogFilterLevel::All, "ALL"),
        (TuiLogFilterLevel::Trace, "TRACE"),
        (TuiLogFilterLevel::Debug, "DEBUG"),
        (TuiLogFilterLevel::Info, "INFO"),
        (TuiLogFilterLevel::Warn, "WARN"),
        (TuiLogFilterLevel::Error, "ERROR"),
    ] {
        s = reduce_storybook(&s, PlaygroundEvent::TuiFilterChanged(lvl), 0.0);
        assert!(s.last_event_summary.contains(name));
    }
    s = reduce_storybook(
        &s,
        PlaygroundEvent::SetInteractionMode(InteractionMode::ForcedState(
            InteractionState::Hovered,
        )),
        0.0,
    );
    assert!(s.last_event_summary.contains("ForcedState"));
    s = reduce_storybook(
        &s,
        PlaygroundEvent::SetInteractionMode(InteractionMode::LiveInteractive),
        0.0,
    );
    assert!(s.last_event_summary.contains("LiveInteractive"));
    s.set_theme_mode(ThemeMode::SolarizedLight);
    assert_eq!(s.theme_mode(), ThemeMode::SolarizedLight);
    Ok(())
}
