//! Deterministic Storybook state presets decoupled from `PipeWire`, OSC, and `.vrm` files.

use serde::{Deserialize, Serialize};
use vstrem_domain::{
    GhostThreshold, MToonShaderParams, ParticleFxPreset, RailShellState, SphericalDirection,
    SystemRuntimeConfig, UnitFloat,
};
use vstrem_i18n::I18nKey;
use vstrem_tokens::{LabColor, SpringSpec};

/// Deterministic preset scenarios for Storybook inspection and headless verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StoryPreset {
    /// Clean idle broadcast: zero staged drafts, steady `60 FPS`, resting controls.
    #[default]
    CleanIdle,
    /// Active broadcast with pending staged draft edits surfacing `StagingCommitBar`.
    LiveWithStagedDrafts,
    /// Animated OSC face-tracking calibration wave driving `GhostThresholdComparator`.
    OscCalibrationWave,
    /// High-load warning scenario with low FPS, high intensity, and overloaded telemetry.
    WarningOverload,
}

impl StoryPreset {
    /// All available Storybook presets in canonical display order.
    pub const ALL: [Self; 4] = [
        Self::CleanIdle,
        Self::LiveWithStagedDrafts,
        Self::OscCalibrationWave,
        Self::WarningOverload,
    ];

    /// Localized Fluent label key for this preset.
    #[must_use]
    pub const fn label(self) -> I18nKey {
        match self {
            Self::CleanIdle => I18nKey::StorybookPresetCleanIdle,
            Self::LiveWithStagedDrafts => I18nKey::StorybookPresetStagedDrafts,
            Self::OscCalibrationWave => I18nKey::StorybookPresetOscWave,
            Self::WarningOverload => I18nKey::StorybookPresetWarningOverload,
        }
    }

    /// Stable CLI slug for this preset.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::CleanIdle => "clean-idle",
            Self::LiveWithStagedDrafts => "live-with-staged-drafts",
            Self::OscCalibrationWave => "osc-calibration-wave",
            Self::WarningOverload => "warning-overload",
        }
    }
}

/// Complete deterministic UI fixture snapshot feeding Storybook primitives.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryFixtureState {
    /// Active preset identifier.
    pub preset: StoryPreset,
    /// Global shell state (`NavRail`, virtual camera, theme, `PiP` corner).
    pub shell: RailShellState,
    /// Number of pending staged draft diffs (`0` when clean).
    pub staged_diff_count: usize,
    /// Simulated broadcast frame rate.
    pub fps: u16,
    /// Live incoming tracking signal for `GhostThresholdComparator` & expression tile.
    pub live_wave_value: UnitFloat,
    /// Ghost-threshold rule (`>=`/`<=` + trigger threshold).
    pub threshold_rule: GhostThreshold,
    /// Generic normalized slider value for horizontal/vertical steppers.
    pub slider_value: UnitFloat,
    /// Selected detent index for `DiscreteNotchedIcon`.
    pub selected_notch: usize,
    /// Selected segment index for `SegmentedGroupMolecule`.
    pub selected_segment: usize,
    /// Toggle state for `UnambiguousSwitch`.
    pub switch_checked: bool,
    /// Whether live expression detection is currently triggered.
    pub live_detected: bool,
    /// 3D orbital direction for `OrbitalDirectionSphere`.
    pub orbital_direction: SphericalDirection,
    /// Live CIELAB color for `CielabRadialColorPicker`.
    pub live_color: LabColor,
    /// Staged CIELAB color for `CielabRadialColorPicker`.
    pub staged_color: LabColor,
    /// Spring curve parameters for `SpringSpeedCurveEditor`.
    pub spring: SpringSpec,
    /// `MToon` shader parameters (`vstrem-domain::shader`) driving `screen-11`.
    pub mtoon: MToonShaderParams,
    /// Particle FX preset (`vstrem-domain::particles`) driving `screen-13`.
    pub particles: ParticleFxPreset,
    /// System runtime & network port config (`vstrem-domain::system`) driving `screen-14`.
    pub system: SystemRuntimeConfig,
}

impl StoryFixtureState {
    /// Projects this Storybook fixture into a pure production-compatible [`crate::templates::StudioViewProps`].
    #[must_use]
    pub fn as_view_props(&self) -> crate::templates::StudioViewProps {
        crate::templates::StudioViewProps {
            shell: self.shell,
            staged_diff_count: self.staged_diff_count,
            fps: self.fps,
            live_wave_value: self.live_wave_value,
            threshold_rule: self.threshold_rule,
            slider_value: self.slider_value,
            selected_notch: self.selected_notch,
            selected_segment: self.selected_segment,
            switch_checked: self.switch_checked,
            live_detected: self.live_detected,
            orbital_direction: self.orbital_direction,
            key_light_direction: SphericalDirection::new(-0.65, 0.55),
            key_light_strength: self.slider_value,
            ambient_fill_power: self.live_wave_value,
            lighting_source_index: self.selected_segment % 2,
            wind_turbulence: self.live_wave_value,
            spring_stiffness: self.slider_value,
            spring_damping: self.live_wave_value,
            spring_gravity: self.threshold_rule.threshold,
            live_color: self.live_color,
            staged_color: self.staged_color,
            spring: self.spring,
            mtoon: self.mtoon,
            particles: self.particles.clone(),
            system: self.system,
            tracking: crate::templates::TrackingViewProps::from_app_state(
                &vstrem_domain::AppState::default(),
                &vstrem_domain::AppState::default(),
            ),
        }
    }

    /// Evaluates a deterministic live wave sample at `phase_rad` for `GhostThresholdComparator`.
    #[must_use]
    pub fn with_wave_phase(&self, phase_rad: f32) -> Self {
        let mut next = self.clone();
        let sample = if phase_rad.is_finite() {
            0.45_f32.mul_add(phase_rad.sin(), 0.5)
        } else {
            0.5
        };
        let wave = UnitFloat::clamped(sample);
        next.live_wave_value = wave;
        next.live_detected = next.threshold_rule.is_triggered(wave);
        next
    }

    /// Applies a scroll-wheel delta to the primary slider and threshold trigger.
    pub fn apply_scroll_delta(&mut self, delta: f32) {
        if !delta.is_finite() {
            return;
        }
        self.slider_value = UnitFloat::clamped(self.slider_value.get() + delta);
        self.threshold_rule.threshold =
            UnitFloat::clamped(self.threshold_rule.threshold.get() + delta);
        self.live_detected = self.threshold_rule.is_triggered(self.live_wave_value);
    }

    /// Toggles the threshold comparator operator (`>=` <-> `<=`) and refreshes detection state.
    pub fn toggle_comparator(&mut self) {
        self.threshold_rule.comparator = self.threshold_rule.comparator.toggle();
        self.live_detected = self.threshold_rule.is_triggered(self.live_wave_value);
    }

    /// Builds a named `ParticleFxPreset` with `OverTime` CIELAB coloration.
    #[must_use]
    pub fn named_particle_preset(name: &str, start: LabColor, end: LabColor) -> ParticleFxPreset {
        ParticleFxPreset {
            name: name.to_owned(),
            appearance: vstrem_domain::ParticleAppearanceModule {
                color_mode: vstrem_domain::ParticleColorMode::OverTime { start, end },
                ..vstrem_domain::ParticleAppearanceModule::default()
            },
            ..ParticleFxPreset::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use vstrem_domain::ThresholdComparator;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{StoryFixtureState, StoryPreset};

    #[test]
    fn presets_produce_distinct_deterministic_states_and_wave_samples()
    -> Result<(), vstrem_tokens::TokenError> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;

        let expected_slugs = [
            "clean-idle",
            "live-with-staged-drafts",
            "osc-calibration-wave",
            "warning-overload",
        ];
        for (preset, slug) in StoryPreset::ALL.into_iter().zip(expected_slugs) {
            let a = StoryFixtureState::from_preset(preset, &palettes, &dims);
            let b = StoryFixtureState::from_preset(preset, &palettes, &dims);
            assert_eq!(a, b);
            assert_eq!(preset.slug(), slug);
            assert_ne!(preset.label().ftl_id(), "");
        }

        let osc = StoryFixtureState::from_preset(StoryPreset::OscCalibrationWave, &palettes, &dims);
        assert!((osc.with_wave_phase(0.0).live_wave_value.get() - 0.5).abs() < 1e-5);
        let peak = osc.with_wave_phase(FRAC_PI_2);
        assert!((peak.live_wave_value.get() - 0.95).abs() < 1e-5);
        assert!(peak.live_detected);

        let trough = osc.with_wave_phase(-FRAC_PI_2);
        assert!((trough.live_wave_value.get() - 0.05).abs() < 1e-5);
        assert!(!trough.live_detected);
        assert!((osc.with_wave_phase(f32::NAN).live_wave_value.get() - 0.5).abs() < 1e-5);

        let mut mutable = osc;
        mutable.apply_scroll_delta(0.1);
        assert!((mutable.slider_value.get() - 0.72).abs() < 1e-5);
        assert!((mutable.threshold_rule.threshold.get() - 0.55).abs() < 1e-5);
        assert!(!mutable.live_detected);
        mutable.apply_scroll_delta(f32::NAN);
        assert!((mutable.slider_value.get() - 0.72).abs() < 1e-5);

        mutable.toggle_comparator();
        assert_eq!(
            mutable.threshold_rule.comparator,
            ThresholdComparator::LessOrEqual
        );
        assert!(mutable.live_detected);
        Ok(())
    }
}
