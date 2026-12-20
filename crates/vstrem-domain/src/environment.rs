//! Wind physics and CIELAB 3-point + timed flash lighting states.

use glam::Vec3;
use serde::{Deserialize, Serialize};
use vstrem_tokens::{LabColor, Srgb8};

use super::primitives::UnitFloat;

/// Pure wind field and `SpringBone` secondary-physics state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindPhysicsState {
    /// Whether directional wind forces are active (`5903`).
    pub enabled: bool,
    /// Whether periodic wind gust pulses are enabled (`5907`).
    #[serde(default = "default_periodic_gusts")]
    pub periodic_gusts: bool,
    /// Horizontal wind direction angle in radians.
    pub direction_rad: f32,
    /// Base wind speed normalized to `[0.0, 1.0]` (`5905`).
    pub speed: UnitFloat,
    /// Deterministic gust turbulence intensity in `[0.0, 1.0]` (`5906`).
    pub gust_strength: UnitFloat,
    /// Peak periodic gust impulse intensity in `[0.0, 1.0]` (`5908`).
    #[serde(default = "default_gust_half")]
    pub gust_peak: UnitFloat,
    /// Normalized periodic gust interval in `[0.0, 1.0]` (`5909`).
    #[serde(default = "default_gust_half")]
    pub gust_interval: UnitFloat,
    /// Global `SpringBone` damping factor in `[0.0, 1.0]`.
    pub spring_damping: UnitFloat,
    /// Global `SpringBone` stiffness multiplier in `[0.0, 1.0]`.
    pub spring_stiffness_scale: UnitFloat,
    /// Gravity multiplier normalized to `[0.0, 1.0]`.
    pub gravity_scale: UnitFloat,
    /// Continuous gust turbulence oscillator phase in radians.
    pub gust_phase_rad: f32,
    /// Computed 3D wind force vector for VRM `SpringBone` simulation.
    pub current_wind_force: Vec3,
}

const fn default_periodic_gusts() -> bool {
    true
}

const fn default_gust_half() -> UnitFloat {
    UnitFloat::clamped(0.5)
}

impl Default for WindPhysicsState {
    fn default() -> Self {
        Self {
            enabled: false,
            periodic_gusts: true,
            direction_rad: 0.0,
            speed: UnitFloat::ZERO,
            gust_strength: UnitFloat::ZERO,
            gust_peak: default_gust_half(),
            gust_interval: default_gust_half(),
            spring_damping: UnitFloat::clamped(0.5),
            spring_stiffness_scale: UnitFloat::ONE,
            gravity_scale: UnitFloat::ONE,
            gust_phase_rad: 0.0,
            current_wind_force: Vec3::ZERO,
        }
    }
}

/// Single directional spot in the 3-point studio lighting rig.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThreePointLight {
    /// Light chromaticity and lightness in CIELAB `L*a*b*`.
    pub color: LabColor,
    /// Normalized light intensity in `[0.0, 1.0]`.
    pub intensity: UnitFloat,
    /// World-space light direction vector.
    pub direction: Vec3,
}

/// Temporized CIELAB flash pulse (e.g., stream alert or stage accent).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TimedFlash {
    /// Flash color in CIELAB `L*a*b*`.
    pub color: LabColor,
    /// Peak flash intensity in `[0.0, 1.0]`.
    pub intensity: UnitFloat,
    /// Remaining lifetime in milliseconds.
    pub remaining_ms: u32,
    /// Original total duration in milliseconds.
    pub duration_ms: u32,
}

/// CPU screen-dominant color synchronization mode.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum ScreenColorSync {
    /// Ambient lighting ignores screen capture color.
    #[default]
    Off,
    /// Ambient lighting blends smoothly toward the sampled screen color in CIELAB.
    Active {
        /// Blend factor in `[0.0, 1.0]`.
        blend: UnitFloat,
    },
}

/// Complete studio CIELAB lighting state (ambient, 3-point rig, screen sync, timed flashes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LightingState {
    /// Global ambient light color in CIELAB `L*a*b*`.
    pub ambient_color: LabColor,
    /// Global ambient intensity in `[0.0, 1.0]`.
    pub ambient_intensity: UnitFloat,
    /// Primary key light.
    pub key_light: ThreePointLight,
    /// Secondary fill light.
    pub fill_light: ThreePointLight,
    /// Back rim light for silhouette separation.
    pub rim_light: ThreePointLight,
    /// Live screen-dominant color adaptation setting.
    pub screen_sync: ScreenColorSync,
    /// Latest sampled screen-dominant color in CIELAB `L*a*b*`.
    pub screen_target_color: LabColor,
    /// Active temporized light flashes.
    pub active_flashes: Vec<TimedFlash>,
}

impl Default for LightingState {
    fn default() -> Self {
        let neutral_white = LabColor::from_srgb8(Srgb8::new(255, 255, 255));
        Self {
            ambient_color: neutral_white,
            ambient_intensity: UnitFloat::clamped(0.35),
            key_light: ThreePointLight {
                color: neutral_white,
                intensity: UnitFloat::clamped(0.85),
                direction: Vec3::new(0.5, 0.7, 0.5),
            },
            fill_light: ThreePointLight {
                color: neutral_white,
                intensity: UnitFloat::clamped(0.4),
                direction: Vec3::new(-0.6, 0.3, 0.5),
            },
            rim_light: ThreePointLight {
                color: neutral_white,
                intensity: UnitFloat::clamped(0.6),
                direction: Vec3::new(0.0, 0.6, -0.8),
            },
            screen_sync: ScreenColorSync::Off,
            screen_target_color: neutral_white,
            active_flashes: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LightingState, ScreenColorSync, WindPhysicsState};

    #[test]
    fn default_wind_and_lighting_states_are_well_formed() {
        let wind = WindPhysicsState::default();
        assert!(!wind.enabled);
        assert!((wind.spring_damping.get() - 0.5).abs() < f32::EPSILON);
        assert!((wind.gravity_scale.get() - 1.0).abs() < f32::EPSILON);

        let light = LightingState::default();
        assert!((light.ambient_intensity.get() - 0.35).abs() < f32::EPSILON);
        assert!((light.key_light.intensity.get() - 0.85).abs() < f32::EPSILON);
        assert_eq!(light.screen_sync, ScreenColorSync::Off);
        assert_eq!(light.active_flashes.len(), 0);
        assert!(super::default_periodic_gusts());
    }
}
