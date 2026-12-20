//! Unit tests and multi-tick `proptest` invariants for `reduce_storybook`.

use std::f32::consts::FRAC_PI_2;

use proptest::prelude::*;
use vstrem_domain::ThresholdComparator;
use vstrem_i18n::I18nKey;
use vstrem_tokens::{LabColor, M3eDimensions, PaletteTokens};

use super::reduce_storybook;
use crate::organisms_tui::TuiLogFilterLevel;
use crate::roles::{InteractionState, WidgetId};
use crate::storybook::fixtures::StoryPreset;
use crate::storybook::playground_state::{
    InteractionMode, PlaygroundEvent, StorybookPlaygroundState,
};

#[test]
fn press_and_release_morph_spring_converges_to_rest_and_prunes()
-> Result<(), vstrem_tokens::TokenError> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);

    s = reduce_storybook(&s, PlaygroundEvent::HoverChanged(Some(WidgetId(1101))), 0.0);
    assert_eq!(s.hovered, Some(WidgetId(1101)));

    s = reduce_storybook(&s, PlaygroundEvent::PointerDown(WidgetId(1101)), 0.0);
    assert_eq!(s.pressed, Some(WidgetId(1101)));
    assert_eq!(s.active_spring_count(), 1);
    assert!(s.needs_continuous_redraw());

    for _ in 0..80 {
        s = reduce_storybook(&s, PlaygroundEvent::Tick, 16.0);
    }
    assert!((s.morph_progress(WidgetId(1101)) - 1.0).abs() < 0.01);

    s = reduce_storybook(&s, PlaygroundEvent::PointerUp(WidgetId(1101)), 0.0);
    assert_eq!(s.pressed, None);
    for _ in 0..100 {
        s = reduce_storybook(&s, PlaygroundEvent::Tick, 16.0);
    }
    assert_eq!(s.active_spring_count(), 0);
    assert!(!s.needs_continuous_redraw());
    assert!(s.morph_springs.is_empty());
    Ok(())
}

#[test]
fn reducer_handles_sliders_notches_and_orbital_spheres() -> Result<(), vstrem_tokens::TokenError> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);

    s = reduce_storybook(&s, PlaygroundEvent::SliderSet(WidgetId(1231), 0.8), 0.0);
    assert!((s.slider_values[&WidgetId(1231)].get() - 0.8).abs() < 1e-5);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Scrolled(WidgetId(1231), I18nKey::SliderValueRole, -0.1),
        0.0,
    );
    assert!((s.slider_values[&WidgetId(1231)].get() - 0.7).abs() < 1e-5);

    s = reduce_storybook(&s, PlaygroundEvent::SliderSet(WidgetId(2004), 0.9), 0.0);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Scrolled(WidgetId(2004), I18nKey::SliderValueRole, -0.5),
        0.0,
    );
    assert!((s.fixture.threshold_rule.threshold.get() - 0.4).abs() < 1e-5);

    s = reduce_storybook(&s, PlaygroundEvent::NotchSelected(WidgetId(2003), 99), 0.0);
    assert_eq!(s.fixture.selected_notch, 4);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Scrolled(WidgetId(2003), I18nKey::SliderValueRole, -0.1),
        0.0,
    );
    assert_eq!(s.fixture.selected_notch, 3);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Scrolled(WidgetId(2003), I18nKey::SliderValueRole, 0.0),
        0.0,
    );
    assert_eq!(s.fixture.selected_notch, 3);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::Scrolled(WidgetId(2003), I18nKey::SliderValueRole, 0.1),
        0.0,
    );
    assert_eq!(s.fixture.selected_notch, 4);
    Ok(())
}

#[test]
fn reducer_handles_color_spring_and_tui_filters() -> Result<(), vstrem_tokens::TokenError> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);

    let lab = LabColor::new(72.0, -15.0, 20.0)?;
    s = reduce_storybook(&s, PlaygroundEvent::ColorPicked(WidgetId(3102), lab), 0.0);
    assert_eq!(s.fixture.staged_color, lab);
    s = reduce_storybook(
        &s,
        PlaygroundEvent::SpringDragged(WidgetId(3103), 500.0, 1.2),
        0.0,
    );
    assert!((s.fixture.spring.stiffness - 500.0).abs() < 1e-4);
    assert!(!s.fixture.spring.allow_overshoot);

    s = reduce_storybook(
        &s,
        PlaygroundEvent::TuiFilterChanged(TuiLogFilterLevel::Warn),
        0.0,
    );
    assert_eq!(s.tui_filter, TuiLogFilterLevel::Warn);
    s = reduce_storybook(&s, PlaygroundEvent::TuiSearchChanged("osc".to_owned()), 0.0);
    assert_eq!(s.tui_search, "osc");
    Ok(())
}

#[test]
fn reducer_handles_modes_wave_staging_and_ignores_non_finite()
-> Result<(), vstrem_tokens::TokenError> {
    let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
    let mut s = StorybookPlaygroundState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);

    s = reduce_storybook(
        &s,
        PlaygroundEvent::SetInteractionMode(InteractionMode::ForcedState(
            InteractionState::Hovered,
        )),
        0.0,
    );
    assert_eq!(s.forced_state(), Some(InteractionState::Hovered));
    s = reduce_storybook(&s, PlaygroundEvent::ToggleLiveWave, 0.0);
    assert!(!s.live_wave_enabled);
    s = reduce_storybook(&s, PlaygroundEvent::SimulateStagedEdit, 0.0);
    assert!(s.fixture.staged_diff_count >= 1);

    let snap = s.clone();
    assert_eq!(
        reduce_storybook(
            &s,
            PlaygroundEvent::SliderSet(WidgetId(2001), f32::NAN),
            0.0,
        ),
        snap
    );
    assert_eq!(
        reduce_storybook(
            &s,
            PlaygroundEvent::Scrolled(WidgetId(2001), I18nKey::SliderValueRole, f32::INFINITY),
            0.0,
        ),
        snap
    );
    assert_eq!(
        reduce_storybook(
            &s,
            PlaygroundEvent::OrbitalDragged(WidgetId(3101), f32::NAN, 0.0),
            0.0,
        ),
        snap
    );
    assert_eq!(reduce_storybook(&s, PlaygroundEvent::Tick, f32::NAN), snap);
    Ok(())
}

proptest! {
    #[test]
    fn scroll_steppers_and_comparator_preserve_bounds_and_toggle_involution(
        deltas in prop::collection::vec(-1.5_f32..1.5, 1..20),
        az_delta in -6.0_f32..6.0,
        el_delta in -4.0_f32..4.0,
    ) {
        let Ok(p) = PaletteTokens::embedded() else {
            prop_assert!(false, "embedded palettes");
            return Ok(());
        };
        let Ok(d) = M3eDimensions::embedded() else {
            prop_assert!(false, "embedded dims");
            return Ok(());
        };
        let mut s = StorybookPlaygroundState::from_preset(StoryPreset::CleanIdle, &p, &d);

        for delta in deltas {
            s = reduce_storybook(
                &s,
                PlaygroundEvent::Scrolled(WidgetId(2001), I18nKey::SliderValueRole, delta),
                16.0,
            );
            let v = s.fixture.slider_value.get();
            prop_assert!(v.is_finite() && (0.0..=1.0).contains(&v));
        }

        let before_cmp = s.fixture.threshold_rule.comparator;
        s = reduce_storybook(&s, PlaygroundEvent::Clicked(WidgetId(1203), I18nKey::ComparatorGreaterEqual), 0.0);
        prop_assert_ne!(s.fixture.threshold_rule.comparator, before_cmp);
        s = reduce_storybook(&s, PlaygroundEvent::Clicked(WidgetId(1203), I18nKey::ComparatorLessEqual), 0.0);
        prop_assert_eq!(s.fixture.threshold_rule.comparator, before_cmp);
        prop_assert!(matches!(
            s.fixture.threshold_rule.comparator,
            ThresholdComparator::GreaterOrEqual | ThresholdComparator::LessOrEqual
        ));

        s = reduce_storybook(&s, PlaygroundEvent::OrbitalDragged(WidgetId(3101), az_delta, el_delta), 0.0);
        prop_assert!(s.fixture.orbital_direction.elevation_rad.abs() <= FRAC_PI_2 + 1e-5);
        prop_assert!(s.fixture.orbital_direction.azimuth_rad.is_finite());
    }
}
