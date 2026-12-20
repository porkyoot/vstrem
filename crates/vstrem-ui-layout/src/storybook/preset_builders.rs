//! Preset constructors for [`StoryFixtureState`].

use vstrem_domain::{
    AmbianceSubView, FaceSubView, GhostThreshold, MToonShaderParams, ParticleFxPreset,
    PipAnchorCorner, RailShellState, ShaderDebugView, ShaderPipelineMode, SignedUnitFloat,
    SphericalDirection, StudioRoute, SystemRuntimeConfig, ThemeMode, ThresholdComparator,
    TurntableState, UnitFloat, VramTextureCap,
};
use vstrem_tokens::{M3eDimensions, PaletteTokens};

use super::fixtures::{StoryFixtureState, StoryPreset};

const fn base_shell() -> RailShellState {
    RailShellState {
        route: StudioRoute::LiveStudio,
        virtual_camera_enabled: true,
        inspector_collapsed: false,
        theme_mode: ThemeMode::SolarizedDark,
        pip_anchor_corner: PipAnchorCorner::BottomRight,
        shader_debug_view: ShaderDebugView::FullRender,
        turntable: TurntableState::Paused,
    }
}

fn build_clean_idle(palettes: &PaletteTokens, dims: &M3eDimensions) -> StoryFixtureState {
    let dark = &palettes.solarized_dark;
    StoryFixtureState {
        preset: StoryPreset::CleanIdle,
        shell: base_shell(),
        staged_diff_count: 0,
        fps: 60,
        live_wave_value: UnitFloat::clamped(0.22),
        threshold_rule: GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(0.55),
            disable_blink_while_active: false,
        },
        slider_value: UnitFloat::clamped(0.50),
        selected_notch: 1,
        selected_segment: 0,
        switch_checked: true,
        live_detected: false,
        orbital_direction: SphericalDirection::new(0.45, 0.35),
        live_color: dark.primary,
        staged_color: dark.primary,
        spring: dims.springs.spatial_spring_default,
        mtoon: MToonShaderParams::default(),
        particles: ParticleFxPreset::default(),
        system: SystemRuntimeConfig::default(),
    }
}

fn build_staged_drafts(palettes: &PaletteTokens, dims: &M3eDimensions) -> StoryFixtureState {
    let dark = &palettes.solarized_dark;
    StoryFixtureState {
        preset: StoryPreset::LiveWithStagedDrafts,
        shell: RailShellState {
            route: StudioRoute::Ambiance(AmbianceSubView::CielabLighting),
            ..base_shell()
        },
        staged_diff_count: 3,
        fps: 60,
        live_wave_value: UnitFloat::clamped(0.68),
        threshold_rule: GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(0.50),
            disable_blink_while_active: true,
        },
        slider_value: UnitFloat::clamped(0.75),
        selected_notch: 2,
        selected_segment: 1,
        switch_checked: true,
        live_detected: true,
        orbital_direction: SphericalDirection::new(-0.85, 0.60),
        live_color: dark.primary,
        staged_color: dark.tertiary,
        spring: dims.springs.spatial_spring_fast,
        mtoon: MToonShaderParams {
            pipeline: ShaderPipelineMode::LilToonStyle,
            shade_toony: UnitFloat::clamped(0.72),
            shade_shift: SignedUnitFloat::clamped(-0.18),
            rim_intensity: UnitFloat::clamped(0.68),
            rim_fresnel_power: UnitFloat::clamped(0.82),
            rim_lift: UnitFloat::clamped(0.28),
            outline_width: UnitFloat::clamped(0.22),
            emissive_multiplier: 1.4,
        },
        particles: ParticleFxPreset {
            name: "Confetti".to_owned(),
            ..ParticleFxPreset::default()
        },
        system: SystemRuntimeConfig::default(),
    }
}

fn build_osc_wave(palettes: &PaletteTokens, dims: &M3eDimensions) -> StoryFixtureState {
    let dark = &palettes.solarized_dark;
    StoryFixtureState {
        preset: StoryPreset::OscCalibrationWave,
        shell: RailShellState {
            route: StudioRoute::Face(FaceSubView::CameraThresholds),
            ..base_shell()
        },
        staged_diff_count: 1,
        fps: 120,
        live_wave_value: UnitFloat::clamped(0.50),
        threshold_rule: GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(0.45),
            disable_blink_while_active: true,
        },
        slider_value: UnitFloat::clamped(0.62),
        selected_notch: 0,
        selected_segment: 2,
        switch_checked: false,
        live_detected: true,
        orbital_direction: SphericalDirection::new(1.10, -0.25),
        live_color: dark.secondary,
        staged_color: dark.primary,
        spring: dims.springs.spatial_spring_default,
        mtoon: MToonShaderParams {
            rim_intensity: UnitFloat::clamped(0.85),
            emissive_multiplier: 1.2,
            ..MToonShaderParams::default()
        },
        particles: ParticleFxPreset {
            name: "Star Aura".to_owned(),
            ..ParticleFxPreset::default()
        },
        system: SystemRuntimeConfig {
            target_fps_cap: 120,
            ..SystemRuntimeConfig::default()
        },
    }
}

fn build_warning_overload(palettes: &PaletteTokens, dims: &M3eDimensions) -> StoryFixtureState {
    let dark = &palettes.solarized_dark;
    StoryFixtureState {
        preset: StoryPreset::WarningOverload,
        shell: RailShellState {
            route: StudioRoute::SystemTelemetryTui,
            virtual_camera_enabled: false,
            ..base_shell()
        },
        staged_diff_count: 7,
        fps: 24,
        live_wave_value: UnitFloat::clamped(0.94),
        threshold_rule: GhostThreshold {
            comparator: ThresholdComparator::LessOrEqual,
            threshold: UnitFloat::clamped(0.30),
            disable_blink_while_active: false,
        },
        slider_value: UnitFloat::clamped(0.95),
        selected_notch: 3,
        selected_segment: 0,
        switch_checked: false,
        live_detected: false,
        orbital_direction: SphericalDirection::new(-2.10, 0.90),
        live_color: dark.warning,
        staged_color: dark.error,
        spring: dims.springs.effects_spring_critically_damped,
        mtoon: MToonShaderParams {
            pipeline: ShaderPipelineMode::Unlit,
            shade_toony: UnitFloat::clamped(0.95),
            shade_shift: SignedUnitFloat::clamped(0.15),
            rim_intensity: UnitFloat::clamped(0.92),
            rim_fresnel_power: UnitFloat::clamped(0.90),
            rim_lift: UnitFloat::clamped(0.45),
            outline_width: UnitFloat::clamped(0.40),
            emissive_multiplier: 2.4,
        },
        particles: StoryFixtureState::named_particle_preset(
            "Soap Bubbles",
            dark.primary,
            dark.tertiary,
        ),
        system: SystemRuntimeConfig {
            target_fps_cap: 60,
            vram_cap: VramTextureCap::Cap4K,
            ..SystemRuntimeConfig::default()
        },
    }
}

impl StoryFixtureState {
    /// Constructs a deterministic fixture snapshot for `preset` using embedded tokens.
    #[must_use]
    pub fn from_preset(
        preset: StoryPreset,
        palettes: &PaletteTokens,
        dims: &M3eDimensions,
    ) -> Self {
        match preset {
            StoryPreset::CleanIdle => build_clean_idle(palettes, dims),
            StoryPreset::LiveWithStagedDrafts => build_staged_drafts(palettes, dims),
            StoryPreset::OscCalibrationWave => build_osc_wave(palettes, dims),
            StoryPreset::WarningOverload => build_warning_overload(palettes, dims),
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AmbianceSubView, FaceSubView, StudioRoute, VramTextureCap};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_clean_idle, build_osc_wave, build_staged_drafts, build_warning_overload};

    #[test]
    fn preset_builders_produce_distinct_fps_and_diff_counts()
    -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let idle = build_clean_idle(&p, &d);
        let staged = build_staged_drafts(&p, &d);
        let osc = build_osc_wave(&p, &d);
        let warn = build_warning_overload(&p, &d);

        assert_eq!(idle.staged_diff_count, 0);
        assert_eq!(staged.staged_diff_count, 3);
        assert_eq!(
            staged.shell.route,
            StudioRoute::Ambiance(AmbianceSubView::CielabLighting)
        );
        assert_eq!(staged.particles.name, "Confetti");
        assert!(staged.orbital_direction.azimuth_rad < 0.0 && staged.mtoon.shade_shift.get() < 0.0);
        assert_eq!((osc.fps, osc.system.target_fps_cap), (120, 120));
        assert_eq!(osc.particles.name, "Star Aura");
        assert!(osc.mtoon.rim_intensity.get() > 0.8 && osc.mtoon.emissive_multiplier > 1.1);
        assert_eq!(
            osc.shell.route,
            StudioRoute::Face(FaceSubView::CameraThresholds)
        );
        assert!(osc.orbital_direction.elevation_rad < 0.0);
        assert_eq!((warn.fps, warn.system.target_fps_cap), (24, 60));
        assert_eq!(warn.particles.name, "Soap Bubbles");
        assert!(matches!(
            warn.particles.appearance.color_mode,
            vstrem_domain::ParticleColorMode::OverTime { .. }
        ));
        assert_eq!(warn.system.vram_cap, VramTextureCap::Cap4K);
        assert_eq!(warn.shell.route, StudioRoute::SystemTelemetryTui);
        assert!(!warn.shell.virtual_camera_enabled && warn.orbital_direction.azimuth_rad < 0.0);
        Ok(())
    }
}
