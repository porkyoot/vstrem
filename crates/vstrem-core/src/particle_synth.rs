//! Pure 3-module Particle FX Synthesizer (`ParticleEmissionModule` + `ParticleMotionModule`).

use core::f32::consts::TAU;

use glam::Vec3;
use vstrem_domain::{
    ParticleColorMode, ParticleEmitMode, ParticleEmitterShape, ParticleFxPreset,
    ParticleMotionModule, RngState, SphericalDirection, StageFxInstance, StageFxKind, StageFxState,
};
use vstrem_tokens::LabColor;

const GRAVITY_ACCEL_M_S2: f32 = -4.9;
const ORBITAL_FORCE_ACCEL_M_S2: f32 = 2.5;

fn resolve_spawn_color(mode: ParticleColorMode, rng: &mut RngState) -> LabColor {
    match mode {
        ParticleColorMode::Fixed(c) => c,
        ParticleColorMode::OverTime { start, .. } => start,
        ParticleColorMode::Random { a, b } => {
            if rng.next_unit_f32() < 0.5 {
                a
            } else {
                b
            }
        }
    }
}

fn sample_shape_kinematics(
    shape: ParticleEmitterShape,
    force_dir: SphericalDirection,
    rng: &mut RngState,
) -> (Vec3, Vec3) {
    match shape {
        ParticleEmitterShape::Cone => {
            let theta = rng.next_unit_f32() * TAU;
            let spread = rng.next_unit_f32() * 0.45;
            let height_t = rng.next_unit_f32();
            let radius = height_t.mul_add(0.28, 0.12);
            let (s, c) = theta.sin_cos();
            let dir = Vec3::new(spread * c, 1.0, spread * s).normalize_or_zero();
            let pos = Vec3::new(
                radius * c,
                height_t.mul_add(0.50, 1.15),
                (radius * 0.35).mul_add(s, 0.28),
            );
            (pos, dir)
        }
        ParticleEmitterShape::Sphere => {
            let u = rng.next_unit_f32().mul_add(2.0, -1.0);
            let theta = rng.next_unit_f32() * TAU;
            let radial = u.mul_add(-u, 1.0).max(0.0).sqrt();
            let (s, c) = theta.sin_cos();
            let dir = Vec3::new(radial * c, u, radial * s).normalize_or_zero();
            (Vec3::new(0.0, 1.35, 0.15) + dir * 0.30, dir)
        }
        ParticleEmitterShape::Box => {
            let ux = rng.next_unit_f32().mul_add(0.9, -0.45);
            let uy = rng.next_unit_f32().mul_add(0.9, -0.45);
            let uz = rng.next_unit_f32().mul_add(0.9, -0.45);
            (
                Vec3::new(ux, 1.35 + uy, 0.15 + uz),
                force_dir.to_unit_vec3(),
            )
        }
    }
}

/// Spawns a single synthesized particle according to `preset` (`shape`, `lifetime_jitter`, `start_speed`).
pub fn spawn_synthesized_particle(
    fx: &mut StageFxState,
    preset: &ParticleFxPreset,
    rng: &mut RngState,
    kind: StageFxKind,
) {
    if fx.max_entities == 0 {
        return;
    }
    let cap = usize::from(fx.max_entities);
    if fx.active.len() >= cap {
        fx.active.remove(0);
    }
    let (position, dir) =
        sample_shape_kinematics(preset.emission.shape, preset.motion.force_direction, rng);
    let speed = if preset.motion.start_speed.is_finite() {
        preset.motion.start_speed.clamp(0.0, 25.0)
    } else {
        1.0
    };
    let jitter = rng.next_unit_f32().mul_add(2.0, -1.0) * preset.emission.lifetime_jitter.get();
    let base_life = if preset.emission.lifetime_s.is_finite() {
        preset.emission.lifetime_s.max(0.05)
    } else {
        1.0
    };
    let life_seconds = (base_life * (1.0 + jitter)).clamp(0.05, 30.0);
    let ttl_ms = vstrem_tokens::f32_to_u32_round_clamped(life_seconds * 1000.0, 30_000).max(1);
    let tint = resolve_spawn_color(preset.appearance.color_mode, rng);
    let id = fx.next_id;
    fx.next_id = fx.next_id.wrapping_add(1);
    fx.active.push(StageFxInstance {
        id,
        kind,
        position,
        velocity: dir * speed,
        tint,
        ttl_ms,
    });
}

/// Accumulates and emits continuous particles when `preset.emission.mode == ContinuousLoop`.
pub fn emit_continuous_loop(
    fx: &mut StageFxState,
    preset: &ParticleFxPreset,
    rng: &mut RngState,
    dt: f32,
) {
    if preset.emission.mode != ParticleEmitMode::ContinuousLoop || dt <= 0.0 {
        return;
    }
    let rate = if preset.emission.rate_per_sec.is_finite() {
        preset.emission.rate_per_sec.clamp(0.0, 240.0)
    } else {
        0.0
    };
    if rate <= 0.0 {
        return;
    }
    let acc = if fx.emit_accumulator.is_finite() {
        fx.emit_accumulator.max(0.0)
    } else {
        0.0
    };
    fx.emit_accumulator = rate.mul_add(dt, acc).min(64.0);
    let emit_count = vstrem_tokens::f32_to_u32_round_clamped(fx.emit_accumulator.floor(), 64);
    if emit_count > 0 {
        fx.emit_accumulator =
            (fx.emit_accumulator - f32::from(u16::try_from(emit_count).unwrap_or(0))).max(0.0);
        for _ in 0..emit_count {
            spawn_synthesized_particle(fx, preset, rng, StageFxKind::Sparkles);
        }
    }
}

/// Applies `ParticleMotionModule` gravity/buoyancy, orbital force, and air drag to `inst`.
pub fn apply_synthesizer_forces(
    inst: &mut StageFxInstance,
    motion: &ParticleMotionModule,
    confetti_gravity_m_s2: f32,
    dt: f32,
) {
    let g_scale = motion.gravity_scale.get();
    if g_scale.abs() > f32::EPSILON {
        inst.velocity.y = (GRAVITY_ACCEL_M_S2 * g_scale).mul_add(dt, inst.velocity.y);
    } else if inst.kind == StageFxKind::Confetti {
        inst.velocity.y = confetti_gravity_m_s2.mul_add(dt, inst.velocity.y);
    }
    if motion.force_direction != SphericalDirection::default() {
        let force = motion.force_direction.to_unit_vec3() * ORBITAL_FORCE_ACCEL_M_S2;
        inst.velocity += force * dt;
    }
    let drag = motion.air_drag.get();
    if drag > 0.0 {
        let factor = (drag * 2.5).mul_add(-dt, 1.0).clamp(0.0, 1.0);
        inst.velocity *= factor;
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        ParticleColorMode, ParticleEmitMode, ParticleEmitterShape, ParticleFxPreset, RngState,
        SignedUnitFloat, SphericalDirection, StageFxState, UnitFloat,
    };
    use vstrem_tokens::{LabColor, TokenError};

    use super::{apply_synthesizer_forces, emit_continuous_loop};

    #[test]
    fn continuous_loop_handles_color_modes_shapes_and_forces() -> Result<(), TokenError> {
        let mut fx = StageFxState::default();
        let mut rng = RngState::new(19);
        let mut preset = ParticleFxPreset::default();
        preset.emission.mode = ParticleEmitMode::ContinuousLoop;
        preset.emission.rate_per_sec = 20.0;
        preset.appearance.color_mode = ParticleColorMode::Random {
            a: LabColor::new(60.0, 10.0, 10.0)?,
            b: LabColor::new(80.0, -10.0, 20.0)?,
        };
        for shape in [
            ParticleEmitterShape::Cone,
            ParticleEmitterShape::Sphere,
            ParticleEmitterShape::Box,
        ] {
            preset.emission.shape = shape;
            emit_continuous_loop(&mut fx, &preset, &mut rng, 0.1);
        }
        assert_eq!(fx.active.len(), 6);

        preset.motion.gravity_scale = SignedUnitFloat::clamped(1.0);
        preset.motion.force_direction = SphericalDirection::new(0.5, 0.2);
        preset.motion.air_drag = UnitFloat::clamped(0.2);
        let v_before = fx.active[0].velocity;
        apply_synthesizer_forces(&mut fx.active[0], &preset.motion, -1.5, 0.05);
        assert_ne!(fx.active[0].velocity, v_before);
        Ok(())
    }
}
