//! Compact 3-module Particle FX Synthesizer domain types (`screen-13-particle-fx-creator`).

use serde::{Deserialize, Serialize};
use vstrem_tokens::{LabColor, Srgb8};

use super::primitives::{SignedUnitFloat, UnitFloat};
use super::stage::PropSlot;
use super::studio::SphericalDirection;

/// Particle emission cadence (`screen-13` Module 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ParticleEmitMode {
    /// Continuous looping particle stream.
    ContinuousLoop,
    /// Single discrete burst (resting default so idle startup does not auto-emit).
    #[default]
    OneShotBurst,
}

/// 3D wireframe emitter volume shape (`screen-13` Module 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ParticleEmitterShape {
    /// Directional cone volume.
    #[default]
    Cone,
    /// Radial sphere volume.
    Sphere,
    /// Axis-aligned box volume.
    Box,
}

/// CIELAB particle coloration mode (`screen-13` Module 3).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ParticleColorMode {
    /// Constant CIELAB color.
    Fixed(LabColor),
    /// Perceptual CIELAB gradient from `start` to `end` over lifetime.
    OverTime {
        /// Initial CIELAB color at spawn.
        start: LabColor,
        /// Final CIELAB color at expiration.
        end: LabColor,
    },
    /// Deterministic seeded random choice between two CIELAB colors.
    Random {
        /// First CIELAB endpoint.
        a: LabColor,
        /// Second CIELAB endpoint.
        b: LabColor,
    },
}

/// Module 1 of the Compact Particle FX Synthesizer: Spawn & Lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleEmissionModule {
    /// Continuous loop vs one-shot burst.
    pub mode: ParticleEmitMode,
    /// 3D emitter volume shape.
    pub shape: ParticleEmitterShape,
    /// Spawn rate in particles per second.
    pub rate_per_sec: f32,
    /// Base particle lifetime in seconds.
    pub lifetime_s: f32,
    /// Lifetime jitter factor in `[0.0, 1.0]`.
    pub lifetime_jitter: UnitFloat,
}

/// Module 2 of the Compact Particle FX Synthesizer: Motion & Orbital Forces.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleMotionModule {
    /// Initial emission speed in meters/second.
    pub start_speed: f32,
    /// Gravity/buoyancy factor in `[-1.0, 1.0]` (`-g` buoyancy to `+g` gravity).
    pub gravity_scale: SignedUnitFloat,
    /// Shared orbital direction for force over time.
    pub force_direction: SphericalDirection,
    /// Air drag coefficient in `[0.0, 1.0]`.
    pub air_drag: UnitFloat,
}

/// Module 3 of the Compact Particle FX Synthesizer: CIELAB Color & Size Over Time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleAppearanceModule {
    /// CIELAB coloration mode.
    pub color_mode: ParticleColorMode,
    /// Normalized spawn size in `[0.0, 1.0]`.
    pub start_size: UnitFloat,
    /// Normalized end-of-life size in `[0.0, 1.0]`.
    pub end_size: UnitFloat,
}

impl Default for ParticleEmissionModule {
    fn default() -> Self {
        Self {
            mode: ParticleEmitMode::OneShotBurst,
            shape: ParticleEmitterShape::Cone,
            rate_per_sec: 16.0,
            lifetime_s: 2.0,
            lifetime_jitter: UnitFloat::clamped(0.2),
        }
    }
}

impl Default for ParticleMotionModule {
    fn default() -> Self {
        Self {
            start_speed: 1.0,
            gravity_scale: SignedUnitFloat::ZERO,
            force_direction: SphericalDirection::default(),
            air_drag: UnitFloat::clamped(0.1),
        }
    }
}

impl Default for ParticleAppearanceModule {
    fn default() -> Self {
        let neutral = LabColor::from_srgb8(Srgb8::new(42, 161, 152));
        Self {
            color_mode: ParticleColorMode::Fixed(neutral),
            start_size: UnitFloat::clamped(0.5),
            end_size: UnitFloat::ZERO,
        }
    }
}

/// Complete 3-module Compact Particle FX Synthesizer preset (`screen-13`).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ParticleFxPreset {
    /// Preset identifier (e.g. Soap Bubbles, Confetti, Star Aura).
    pub name: String,
    /// Optional bone/desk anchor (`None` = World Space).
    pub anchor: Option<PropSlot>,
    /// Module 1: Emission & lifetime.
    pub emission: ParticleEmissionModule,
    /// Module 2: Velocity, gravity, orbital force & drag.
    pub motion: ParticleMotionModule,
    /// Module 3: CIELAB color & size over time.
    pub appearance: ParticleAppearanceModule,
}

#[cfg(test)]
mod tests {
    use super::{ParticleColorMode, ParticleEmitMode, ParticleEmitterShape, ParticleFxPreset};

    #[test]
    fn default_particle_fx_preset_is_well_formed() {
        let preset = ParticleFxPreset::default();
        assert_eq!(preset.name, "");
        assert!(preset.anchor.is_none());
        assert_eq!(preset.emission.mode, ParticleEmitMode::OneShotBurst);
        assert_eq!(preset.emission.shape, ParticleEmitterShape::Cone);
        assert!((preset.emission.rate_per_sec - 16.0).abs() < f32::EPSILON);
        assert!((preset.emission.lifetime_s - 2.0).abs() < f32::EPSILON);
        assert!((preset.motion.start_speed - 1.0).abs() < f32::EPSILON);
        assert!(matches!(
            preset.appearance.color_mode,
            ParticleColorMode::Fixed(_)
        ));
        assert!((preset.appearance.start_size.get() - 0.5).abs() < f32::EPSILON);
        assert!((preset.appearance.end_size.get()).abs() < f32::EPSILON);
    }
}
