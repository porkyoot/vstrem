//! Pure application view-model [`StudioViewProps`] decoupling `pages/` from Storybook fixtures.

use vstrem_domain::{
    AppState, AspectRatioPreset, AvatarAssetPath, AvatarLibraryState, GhostThreshold,
    MToonShaderParams, ParticleFxPreset, PipeWireTransportMode, RailShellState, ScreenColorSync,
    SphericalDirection, SystemRuntimeConfig, ThresholdComparator, UnitFloat,
};
use vstrem_tokens::{LabColor, M3eDimensions, PaletteTokens, SpringSpec};

use super::sub_props::{
    LiveStudioViewProps, PropsFxViewProps, SpringGroupViewProps, SystemTelemetryViewProps,
    WindViewProps,
};
use super::tracking_props::TrackingViewProps;

/// Pure UI view-model feeding [`crate::templates::build_shell_layout`] and all 14 studio pages.
///
/// Constructible both from `BroadcastStore<AppState>` in production (`from_app_state`) and
/// from `StoryFixtureState` in Storybook (`as_view_props`), with zero catch-all UI fields.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioViewProps {
    /// Persistent Navigation Rail, virtual camera, inspector collapse, theme, and `PiP` corner.
    pub shell: RailShellState,
    /// Number of pending staged diffs between `live` and `staged` (`0` when clean).
    pub staged_diff_count: usize,
    /// Live broadcast frame rate (`FPS`).
    pub fps: u16,
    /// Default Ghost-threshold rule (`>=`/`<=` + trigger threshold).
    pub threshold_rule: GhostThreshold,
    /// Selected detent index for `DiscreteNotchedIcon` (`aspect_ratio`).
    pub selected_notch: usize,
    /// Typed `screen-01` Live Studio camera, rotary pod, and prop controls.
    pub live: LiveStudioViewProps,
    /// Active loaded `.vrm` path (`screen-02`).
    pub active_avatar_path: Option<AvatarAssetPath>,
    /// `.vrm` Avatar Library catalog and version filters (`screen-02`).
    pub avatar_library: AvatarLibraryState,
    /// 3D orbital direction for Wind `OrbitalDirectionSphere` (`screen-01`, `screen-09`).
    pub orbital_direction: SphericalDirection,
    /// Live wind speed feeding the `screen-01` Wind rotary sphere (`5131`).
    pub live_wind_strength: UnitFloat,
    /// Live key-light intensity feeding the `screen-01` Light rotary sphere (`5132`).
    pub live_key_light_strength: UnitFloat,
    /// 3D orbital direction for Key Light `OrbitalDirectionSphere` (`screen-01`, `screen-10`).
    pub key_light_direction: SphericalDirection,
    /// Main key light intensity (`screen-10`).
    pub key_light_strength: UnitFloat,
    /// Ambient fill power (`screen-10`).
    pub ambient_fill_power: UnitFloat,
    /// Active light source segment (`0` = Fixed CIELAB, `1` = Auto Screen).
    pub lighting_source_index: usize,
    /// Typed `screen-09` Studio Wind & periodic gust view-model.
    pub wind: WindViewProps,
    /// Typed `screen-05` `SpringBoneGroup` view-model (`Hair`, `Ears`, `Cape`).
    pub spring_group: SpringGroupViewProps,
    /// Live CIELAB color for `CielabRadialColorPicker`.
    pub live_color: LabColor,
    /// Staged CIELAB color for `CielabRadialColorPicker`.
    pub staged_color: LabColor,
    /// Spring curve parameters for `SpringSpeedCurveEditor` (`screen-08`).
    pub spring: SpringSpec,
    /// `MToon` shader parameters (`screen-11`).
    pub mtoon: MToonShaderParams,
    /// Particle FX preset (`screen-13`).
    pub particles: ParticleFxPreset,
    /// Typed `screen-12` & `screen-13` Props & FX view-model.
    pub props_fx: PropsFxViewProps,
    /// System runtime & network port config (`screen-14`).
    pub system: SystemRuntimeConfig,
    /// Honest Linux media (`PipeWire` / `DMA-BUF`) & active OSC telemetry (`screen-14`).
    pub telemetry: SystemTelemetryViewProps,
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

impl StudioViewProps {
    /// Constructs [`StudioViewProps`] from `BroadcastStore<AppState>` live & staged snapshots.
    #[must_use]
    pub fn from_app_state(
        live: &AppState,
        staged: &AppState,
        shell: &RailShellState,
        staged_diff_count: usize,
    ) -> Self {
        let sync_active = !matches!(staged.lighting.screen_sync, ScreenColorSync::Off);
        Self {
            shell: *shell,
            staged_diff_count,
            fps: staged.system.target_fps_cap,
            threshold_rule: default_threshold_rule(staged),
            selected_notch: aspect_notch(live.camera.aspect_ratio),
            live: LiveStudioViewProps::from_live(live),
            active_avatar_path: staged.avatar_path.clone(),
            avatar_library: staged.avatar_library.clone(),
            orbital_direction: SphericalDirection::new(
                core::f32::consts::FRAC_PI_2 - staged.wind.direction_rad,
                0.25,
            ),
            live_wind_strength: live.wind.speed,
            live_key_light_strength: live.lighting.key_light.intensity,
            key_light_direction: SphericalDirection::from_vec3(staged.lighting.key_light.direction),
            key_light_strength: staged.lighting.key_light.intensity,
            ambient_fill_power: staged.lighting.ambient_intensity,
            lighting_source_index: usize::from(sync_active),
            wind: WindViewProps::from_wind(&staged.wind),
            spring_group: SpringGroupViewProps::from_staged(staged),
            live_color: live.lighting.key_light.color,
            staged_color: staged.lighting.key_light.color,
            spring: SpringSpec {
                stiffness: staged.tracking_tuning.transition_stiffness,
                damping_ratio: staged.tracking_tuning.transition_damping,
                allow_overshoot: staged.tracking_tuning.transition_damping < 1.0,
            },
            mtoon: staged.mtoon,
            particles: staged.particle_preset.clone(),
            props_fx: PropsFxViewProps::from_staged(staged),
            system: staged.system,
            telemetry: SystemTelemetryViewProps::from_live(live),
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

    /// Overrides the measured frame time in milliseconds (`screen-14`).
    #[must_use]
    pub const fn with_frame_time_ms(mut self, frame_time_ms: f32) -> Self {
        self.telemetry.frame_time_ms = frame_time_ms;
        self
    }

    /// Overrides the negotiated `PipeWire` frame transport mode (`screen-14`).
    #[must_use]
    pub const fn with_pipewire_mode(mut self, mode: PipeWireTransportMode) -> Self {
        self.telemetry.pipewire_mode = mode;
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
    use vstrem_domain::{
        AppState, AspectRatioPreset, PipeWireTransportMode, RailShellState, ScreenColorSync,
        UnitFloat,
    };
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::StudioViewProps;

    #[test]
    fn constructs_from_app_state_and_tokens() -> Result<(), vstrem_tokens::TokenError> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let mut app = AppState::default();
        let props = StudioViewProps::from_app_state(&app, &app, &RailShellState::default(), 2)
            .with_fps(90)
            .with_frame_time_ms(11.1)
            .with_pipewire_mode(PipeWireTransportMode::CpuShmRgba);
        assert_eq!(props.staged_diff_count, 2);
        assert_eq!(props.fps, 90);
        assert_eq!(props.selected_notch, 1);
        assert!(!props.live.auto_screen_sync);
        assert_eq!(
            props.telemetry.pipewire_mode,
            PipeWireTransportMode::CpuShmRgba
        );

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
            assert!(mapped.live.auto_screen_sync);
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
