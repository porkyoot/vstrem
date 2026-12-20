//! Pure state reducer `reduce_storybook(state, event, dt_ms)` for interactive Storybook controls.

use std::f32::consts::TAU;

use vstrem_domain::{SphericalDirection, Spring1D, UnitFloat};

use super::playground_clicks::handle_click;
use super::playground_state::{InteractionMode, PlaygroundEvent, StorybookPlaygroundState};
use crate::organisms_tui::TuiLogFilterLevel;
use crate::roles::WidgetId;

const fn tui_level_name(level: TuiLogFilterLevel) -> &'static str {
    match level {
        TuiLogFilterLevel::All => "ALL",
        TuiLogFilterLevel::Trace => "TRACE",
        TuiLogFilterLevel::Debug => "DEBUG",
        TuiLogFilterLevel::Info => "INFO",
        TuiLogFilterLevel::Warn => "WARN",
        TuiLogFilterLevel::Error => "ERROR",
    }
}

const fn mode_name(mode: InteractionMode) -> &'static str {
    match mode {
        InteractionMode::LiveInteractive => "LiveInteractive",
        InteractionMode::ForcedState(_) => "ForcedState",
    }
}

fn step_all_springs(state: &mut StorybookPlaygroundState, dt_s: f32) {
    for spring in state.morph_springs.values_mut() {
        spring.step(dt_s);
    }
    state
        .morph_springs
        .retain(|_, s| !(s.is_settled() && s.target() <= 0.0));
    for spring in state.switch_springs.values_mut() {
        spring.step(dt_s);
    }
}

fn step_live_wave(state: &mut StorybookPlaygroundState, dt_s: f32) {
    if state.live_wave_enabled {
        state.wave_phase = dt_s.mul_add(1.8, state.wave_phase) % TAU;
        state.fixture = state.fixture.with_wave_phase(state.wave_phase);
    }
}

fn apply_slider_value(state: &mut StorybookPlaygroundState, id: WidgetId, value: f32) {
    if !value.is_finite() {
        return;
    }
    let unit = UnitFloat::clamped(value);
    if id.0 == 1231 || id.0 == 1232 {
        state.slider_values.insert(id, unit);
    } else if id.0 == 2004 {
        state.fixture.threshold_rule.threshold = unit;
        state.fixture.live_detected = state
            .fixture
            .threshold_rule
            .is_triggered(state.fixture.live_wave_value);
    } else {
        state.fixture.slider_value = unit;
    }
    state.last_event_summary = format!("SliderChanged(#{}, {:.2})", id.0, unit.get());
}

fn apply_scroll(state: &mut StorybookPlaygroundState, id: WidgetId, delta: f32) {
    if !delta.is_finite() {
        return;
    }
    match id.0 {
        1231 | 1232 => {
            let cur = state
                .slider_values
                .get(&id)
                .copied()
                .unwrap_or(UnitFloat::ZERO);
            apply_slider_value(state, id, cur.get() + delta);
        }
        2003 => {
            let next = if delta > 0.0 {
                (state.fixture.selected_notch + 1).min(4)
            } else if delta < 0.0 {
                state.fixture.selected_notch.saturating_sub(1)
            } else {
                state.fixture.selected_notch
            };
            state.fixture.selected_notch = next;
            state.last_event_summary = format!("NotchSelected(#{}, {next})", id.0);
        }
        2004 => {
            let rule = state.fixture.threshold_rule;
            apply_slider_value(state, id, rule.threshold.get() + delta);
        }
        3101 | 3112 | 3113 => apply_orbital_drag(state, id, 0.0, delta * 2.0),
        _ => apply_slider_value(state, id, state.fixture.slider_value.get() + delta),
    }
}

fn apply_orbital_drag(state: &mut StorybookPlaygroundState, id: WidgetId, d_az: f32, d_el: f32) {
    if !d_az.is_finite() || !d_el.is_finite() {
        return;
    }
    let target = if id.0 == 3113 {
        &mut state.secondary_orbital
    } else {
        &mut state.fixture.orbital_direction
    };
    let next = SphericalDirection::new(target.azimuth_rad + d_az, target.elevation_rad + d_el);
    *target = next;
    state.last_event_summary = format!(
        "Orbital(#{}, az={:+.0}°, el={:+.0}°)",
        id.0,
        next.azimuth_rad.to_degrees(),
        next.elevation_rad.to_degrees()
    );
}

fn apply_pointer_and_editors(state: &mut StorybookPlaygroundState, event: &PlaygroundEvent) {
    match *event {
        PlaygroundEvent::PointerDown(id) => {
            state.pressed = Some(id);
            let spec = state.fast_spring;
            state
                .morph_springs
                .entry(id)
                .or_insert_with(|| Spring1D::new(0.0, spec))
                .set_target(1.0);
        }
        PlaygroundEvent::PointerUp(id) => {
            if state.pressed == Some(id) {
                state.pressed = None;
            }
            if let Some(spring) = state.morph_springs.get_mut(&id) {
                spring.set_target(0.0);
            }
        }
        PlaygroundEvent::ColorPicked(id, lab) => {
            state.fixture.staged_color = lab;
            state.last_event_summary = format!("ColorPicked(#{}, L*{:.0})", id.0, lab.l());
        }
        PlaygroundEvent::SpringDragged(id, stiffness, damping)
            if stiffness.is_finite() && damping.is_finite() =>
        {
            state.fixture.spring.stiffness = stiffness.clamp(60.0, 800.0);
            state.fixture.spring.damping_ratio = damping.clamp(0.2, 2.0);
            state.fixture.spring.allow_overshoot = state.fixture.spring.damping_ratio < 1.0;
            state.last_event_summary = format!(
                "SpringCurve(#{}, k={:.0} d={:.2})",
                id.0, state.fixture.spring.stiffness, state.fixture.spring.damping_ratio
            );
        }
        _ => {}
    }
}

fn apply_mode_or_tui(state: &mut StorybookPlaygroundState, event: PlaygroundEvent) {
    match event {
        PlaygroundEvent::TuiFilterChanged(lvl) => {
            state.tui_filter = lvl;
            state.last_event_summary = format!("TuiFilter({})", tui_level_name(lvl));
        }
        PlaygroundEvent::TuiSearchChanged(query) => {
            state.tui_search = query;
            state.last_event_summary = format!("TuiSearch(\"{}\")", state.tui_search);
        }
        PlaygroundEvent::SetInteractionMode(mode) => {
            state.mode = mode;
            state.last_event_summary = format!("Mode({})", mode_name(mode));
        }
        PlaygroundEvent::ToggleLiveWave => {
            state.live_wave_enabled = !state.live_wave_enabled;
            state.last_event_summary = format!("LiveWave({})", state.live_wave_enabled);
        }
        PlaygroundEvent::SimulateStagedEdit => {
            state.fixture.staged_diff_count = state.fixture.staged_diff_count.saturating_add(1);
            state.last_event_summary =
                format!("StagedEdit(+1 => {})", state.fixture.staged_diff_count);
        }
        other => apply_pointer_and_editors(state, &other),
    }
}

/// Pure reducer advancing [`StorybookPlaygroundState`] by `event` and frame step `dt_ms`.
#[must_use]
pub fn reduce_storybook(
    state: &StorybookPlaygroundState,
    event: PlaygroundEvent,
    dt_ms: f32,
) -> StorybookPlaygroundState {
    let mut next = state.clone();
    let step_secs = if dt_ms.is_finite() {
        (dt_ms * 0.001).clamp(0.0, 0.05)
    } else {
        0.0
    };
    match event {
        PlaygroundEvent::Tick => {
            step_all_springs(&mut next, step_secs);
            step_live_wave(&mut next, step_secs);
        }
        PlaygroundEvent::HoverChanged(id) => next.hovered = id,
        PlaygroundEvent::Clicked(id, key) => handle_click(&mut next, id, key),
        PlaygroundEvent::SliderSet(id, value) => apply_slider_value(&mut next, id, value),
        PlaygroundEvent::Scrolled(id, _, delta) => apply_scroll(&mut next, id, delta),
        PlaygroundEvent::NotchSelected(id, idx) => {
            next.fixture.selected_notch = idx.min(4);
            next.last_event_summary =
                format!("NotchSelected(#{}, {})", id.0, next.fixture.selected_notch);
        }
        PlaygroundEvent::OrbitalDragged(id, d_az, d_el) => {
            apply_orbital_drag(&mut next, id, d_az, d_el);
        }
        other => apply_mode_or_tui(&mut next, other),
    }
    next
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::reduce_storybook;
    use crate::storybook::fixtures::StoryPreset;
    use crate::storybook::playground_state::{PlaygroundEvent, StorybookPlaygroundState};

    #[test]
    fn tick_advances_live_wave_deterministically() -> Result<(), vstrem_tokens::TokenError> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let s = StorybookPlaygroundState::from_preset(StoryPreset::OscCalibrationWave, &p, &d);
        let next = reduce_storybook(&s, PlaygroundEvent::Tick, 16.0);
        assert!(next.wave_phase > s.wave_phase);
        Ok(())
    }
}

#[cfg(test)]
#[path = "playground_reduce_tests.rs"]
mod prop_tests;
