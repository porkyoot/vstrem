//! Pure application view-model [`StudioViewProps`] decoupling `pages/` from Storybook fixtures.

use vstrem_domain::{
    AppState, AspectRatioPreset, GhostThreshold, MToonShaderParams, ParticleFxPreset,
    RailShellState, ScreenColorSync, SphericalDirection, SystemRuntimeConfig, ThresholdComparator,
    UnitFloat,
};
use vstrem_tokens::{LabColor, M3eDimensions, PaletteTokens, SpringSpec};

use super::tracking_props::TrackingViewProps;

/// Pure UI view-model feeding [`crate::templates::build_shell_layout`] and all 14 studio pages.
///
/// Constructible both from `BroadcastStore<AppState>` in production (`from_app_state`) and
/// from `StoryFixtureState` in Storybook.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioViewProps {
    /// Persistent Navigation Rail, virtual camera, inspector collapse, theme, and `PiP` corner.
    pub shell: RailShellState,
    /// Number of pending staged diffs between `live` and `staged` (`0` when clean).
    pub staged_diff_count: usize,
    /// Live broadcast frame rate (`FPS`).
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
    /// 3D orbital direction for Wind `OrbitalDirectionSphere`.
    pub orbital_direction: SphericalDirection,
    /// 3D orbital direction for Key Light `OrbitalDirectionSphere` (`screen-01`, `screen-10`).
    pub key_light_direction: SphericalDirection,
    /// Main key light intensity (`screen-10`).
    pub key_light_strength: UnitFloat,
    /// Ambient fill power (`screen-10`).
    pub ambient_fill_power: UnitFloat,
    /// Active light source segment (`0` = Fixed CIELAB, `1` = Auto Screen).
    pub lighting_source_index: usize,
    /// Wind turbulence / gust strength (`screen-09`).
    pub wind_turbulence: UnitFloat,
    /// `SpringBone` stiffness slider value (`screen-05`).
    pub spring_stiffness: UnitFloat,
    /// `SpringBone` damping slider value (`screen-05`).
    pub spring_damping: UnitFloat,
    /// `SpringBone` gravity slider value (`screen-05`).
    pub spring_gravity: UnitFloat,
    /// Live CIELAB color for `CielabRadialColorPicker`.
    pub live_color: LabColor,
    /// Staged CIELAB color for `CielabRadialColorPicker`.
    pub staged_color: LabColor,
    /// Spring curve parameters for `SpringSpeedCurveEditor`.
    pub spring: SpringSpec,
    /// `MToon` shader parameters (`screen-11`).
    pub mtoon: MToonShaderParams,
    /// Particle FX preset (`screen-13`).
    pub particles: ParticleFxPreset,
    /// System runtime & network port config (`screen-14`).
    pub system: SystemRuntimeConfig,
    /// Live tracking, ghost-threshold, eye-gaze, and bone-offset view-model (`03, 04, 06..08`).
    pub tracking: TrackingViewProps,
}

const fn aspect_notch(aspect: AspectRatioPreset) -> usize {
    match aspect {
        AspectRatioPreset::Ultrawide21x9 => 0,
        AspectRatioPreset::Classic4x3 => 2,
        AspectRatioPreset::Square1x1 => 3,
        AspectRatioPreset::Vertical9x16 => 4,
        AspectRatioPreset::Widescreen16x9 => 1,
    }
}

fn default_threshold_rule(staged: &AppState) -> GhostThreshold {
    staged
        .expression_thresholds
        .values()
        .next()
        .copied()
        .unwrap_or(GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(0.5),
            disable_blink_while_active: false,
        })
}

fn default_spring_spec() -> SpringSpec {
    M3eDimensions::embedded().map_or(
        SpringSpec {
            stiffness: 380.0,
            damping_ratio: 0.85,
            allow_overshoot: false,
        },
        |d| d.springs.spatial_spring_default,
    )
}

impl StudioViewProps {
    /// Constructs [`StudioViewProps`] from `BroadcastStore<AppState>` live & staged snapshots.
    #[must_use]
    pub fn from_app_state(
        live: &AppState,
        staged: &AppState,
        shell: &RailShellState,
        staged_diff_count: usize,
    ) -> Self {
        let threshold_rule = default_threshold_rule(staged);
        let live_wave_value = live.expression.current_emotion_weight;
        let active_group = staged.spring_groups.first();
        let sync_active = !matches!(staged.lighting.screen_sync, ScreenColorSync::Off);
        Self {
            shell: *shell,
            staged_diff_count,
            fps: staged.system.target_fps_cap,
            live_wave_value,
            threshold_rule,
            slider_value: staged.wind.speed,
            selected_notch: aspect_notch(live.camera.aspect_ratio),
            selected_segment: shell.shader_debug_view.index(),
            switch_checked: sync_active,
            live_detected: threshold_rule.is_triggered(live_wave_value),
            orbital_direction: SphericalDirection::new(
                core::f32::consts::FRAC_PI_2 - staged.wind.direction_rad,
                0.25,
            ),
            key_light_direction: SphericalDirection::from_vec3(staged.lighting.key_light.direction),
            key_light_strength: staged.lighting.key_light.intensity,
            ambient_fill_power: staged.lighting.ambient_intensity,
            lighting_source_index: usize::from(sync_active),
            wind_turbulence: staged.wind.gust_strength,
            spring_stiffness: active_group
                .map_or(staged.wind.spring_stiffness_scale, |g| g.stiffness),
            spring_damping: active_group.map_or(staged.wind.spring_damping, |g| g.damping),
            spring_gravity: active_group.map_or(staged.wind.gravity_scale, |g| g.gravity),
            live_color: live.lighting.key_light.color,
            staged_color: staged.lighting.key_light.color,
            spring: SpringSpec {
                stiffness: staged.tracking_tuning.transition_stiffness,
                damping_ratio: staged.tracking_tuning.transition_damping,
                allow_overshoot: default_spring_spec().allow_overshoot,
            },
            mtoon: staged.mtoon,
            particles: staged.particle_preset.clone(),
            system: staged.system,
            tracking: TrackingViewProps::from_app_state(live, staged),
        }
    }

    /// Overrides the formatted OSC telemetry status badge string (`screen-03`).
    #[must_use]
    pub fn with_osc_badge(mut self, text: String, receiving: bool) -> Self {
        self.tracking.osc_badge_text = text;
        self.tracking.osc_receiving = receiving;
        self
    }

    /// Overrides the simulated/measured broadcast frame rate (`FPS`).
    #[must_use]
    pub const fn with_fps(mut self, fps: u16) -> Self {
        self.fps = fps;
        self
    }

    /// Builds default resting [`StudioViewProps`] from embedded palettes & dimensions.
    #[must_use]
    pub fn default_with_tokens(palettes: &PaletteTokens, dims: &M3eDimensions) -> Self {
        let state = AppState::default();
        let mut props = Self::from_app_state(&state, &state, &RailShellState::default(), 0);
        props.live_color = palettes.solarized_dark.primary;
        props.staged_color = palettes.solarized_dark.primary;
        props.spring = dims.springs.spatial_spring_default;
        props
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppState, AspectRatioPreset, RailShellState, ScreenColorSync, UnitFloat};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::StudioViewProps;

    #[test]
    fn constructs_from_app_state_and_tokens() -> Result<(), vstrem_tokens::TokenError> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let mut app = AppState::default();
        let props =
            StudioViewProps::from_app_state(&app, &app, &RailShellState::default(), 2).with_fps(90);
        assert_eq!(props.staged_diff_count, 2);
        assert_eq!(props.fps, 90);
        assert_eq!(props.selected_notch, 1);
        assert!(!props.switch_checked);

        app.lighting.screen_sync = ScreenColorSync::Active {
            blend: UnitFloat::ONE,
        };
        app.wind.direction_rad = 0.5;
        for (preset, expected_notch) in [
            (AspectRatioPreset::Ultrawide21x9, 0),
            (AspectRatioPreset::Widescreen16x9, 1),
            (AspectRatioPreset::Classic4x3, 2),
            (AspectRatioPreset::Square1x1, 3),
            (AspectRatioPreset::Vertical9x16, 4),
        ] {
            app.camera.aspect_ratio = preset;
            let mapped = StudioViewProps::from_app_state(&app, &app, &RailShellState::default(), 0);
            assert_eq!(mapped.selected_notch, expected_notch);
            assert!(mapped.switch_checked);
            assert!(
                (mapped.orbital_direction.azimuth_rad - (core::f32::consts::FRAC_PI_2 - 0.5)).abs()
                    < 1e-5
            );
        }

        let def = StudioViewProps::default_with_tokens(&palettes, &dims);
        assert_eq!(def.staged_diff_count, 0);
        Ok(())
    }
}
