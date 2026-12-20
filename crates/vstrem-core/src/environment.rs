//! Pure 3D polar wind force solver and `SpringBone` stiffness/gravity multiplier.

use core::f32::consts::TAU;

use glam::Vec3;
use vstrem_domain::{RngState, WindPhysicsState};

const GUST_FREQ_HZ: f32 = 0.45;
const MAX_WIND_FORCE_N: f32 = 12.0;

/// Replaces the active wind physics configuration while sanitizing non-finite angles.
pub fn set_wind(wind: &mut WindPhysicsState, mut next: WindPhysicsState) {
    if !next.direction_rad.is_finite() {
        next.direction_rad = 0.0;
    }
    if !next.gust_phase_rad.is_finite() {
        next.gust_phase_rad = 0.0;
    }
    if !next.current_wind_force.is_finite() {
        next.current_wind_force = Vec3::ZERO;
    }
    *wind = next;
}

/// Computes the 3D wind force vector for VRM `SpringBone` chains on every `Tick`.
pub fn tick(wind: &mut WindPhysicsState, rng: &mut RngState, dt_s: f32) {
    if !dt_s.is_finite() || dt_s <= 0.0 {
        return;
    }
    if !wind.enabled {
        wind.current_wind_force = Vec3::ZERO;
        return;
    }
    let dt = dt_s.min(10.0);
    let interval_scale = wind.gust_interval.get().mul_add(1.5, 0.25);
    let freq_hz = GUST_FREQ_HZ / interval_scale;
    wind.gust_phase_rad = (TAU * freq_hz)
        .mul_add(dt, wind.gust_phase_rad)
        .rem_euclid(TAU);

    let gust_wave = if wind.periodic_gusts {
        f32::midpoint(1.0, wind.gust_phase_rad.sin()) * (wind.gust_peak.get() * 2.0)
    } else {
        0.0
    };
    let micro_jitter = (rng.next_unit_f32() - 0.5) * 0.1 * wind.gust_strength.get();
    let magnitude = (wind
        .gust_strength
        .get()
        .mul_add(gust_wave, wind.speed.get())
        + micro_jitter)
        .clamp(0.0, 2.0)
        * MAX_WIND_FORCE_N;

    let dir = if wind.direction_rad.is_finite() {
        wind.direction_rad
    } else {
        0.0
    };
    let vertical = 0.08 * wind.gust_strength.get() * wind.gust_phase_rad.cos() * MAX_WIND_FORCE_N;
    wind.current_wind_force = Vec3::new(dir.cos() * magnitude, vertical, dir.sin() * magnitude);
}

/// Returns the global `(stiffness_scale, gravity_scale)` multipliers for VRM `SpringBone` solvers.
#[must_use]
pub const fn spring_multipliers(wind: &WindPhysicsState) -> (f32, f32) {
    (wind.spring_stiffness_scale.get(), wind.gravity_scale.get())
}

#[cfg(test)]
mod tests {
    use core::f32::consts::{FRAC_PI_4, TAU};
    use glam::Vec3;
    use vstrem_domain::{RngState, UnitFloat, WindPhysicsState};

    use super::{GUST_FREQ_HZ, MAX_WIND_FORCE_N, set_wind, spring_multipliers, tick};

    #[test]
    fn set_wind_sanitizes_non_finite_and_preserves_finite_values() {
        let mut wind = WindPhysicsState::default();
        set_wind(
            &mut wind,
            WindPhysicsState {
                enabled: true,
                direction_rad: 1.2,
                gust_phase_rad: 0.7,
                current_wind_force: Vec3::new(1.0, 2.0, 3.0),
                ..WindPhysicsState::default()
            },
        );
        assert!((wind.direction_rad - 1.2).abs() < 1e-5);
        assert!((wind.gust_phase_rad - 0.7).abs() < 1e-5);
        assert_eq!(wind.current_wind_force, Vec3::new(1.0, 2.0, 3.0));

        set_wind(
            &mut wind,
            WindPhysicsState {
                direction_rad: f32::NAN,
                gust_phase_rad: f32::INFINITY,
                current_wind_force: Vec3::NAN,
                ..WindPhysicsState::default()
            },
        );
        assert!((wind.direction_rad).abs() < f32::EPSILON);
        assert!((wind.gust_phase_rad).abs() < f32::EPSILON);
        assert_eq!(wind.current_wind_force, Vec3::ZERO);
    }

    #[test]
    fn tick_computes_exact_polar_3d_wind_vector_and_guards_dt() {
        let mut wind = WindPhysicsState {
            enabled: true,
            direction_rad: FRAC_PI_4,
            speed: UnitFloat::clamped(0.5),
            gust_strength: UnitFloat::clamped(0.4),
            spring_stiffness_scale: UnitFloat::clamped(0.8),
            gravity_scale: UnitFloat::clamped(0.75),
            ..WindPhysicsState::default()
        };
        let mut rng = RngState::new(11);
        let mut rng_ref = rng;

        tick(&mut wind, &mut rng, f32::NAN);
        assert_eq!(wind.current_wind_force, Vec3::ZERO);

        tick(&mut wind, &mut rng, 0.25);
        let phase = (TAU * GUST_FREQ_HZ * 0.25).rem_euclid(TAU);
        let wave = f32::midpoint(1.0, phase.sin());
        let jitter = (rng_ref.next_unit_f32() - 0.5) * 0.1 * 0.4;
        let mag = (0.4_f32.mul_add(wave, 0.5) + jitter) * MAX_WIND_FORCE_N;
        let expected_x = FRAC_PI_4.cos() * mag;
        let expected_y = 0.08 * 0.4 * phase.cos() * MAX_WIND_FORCE_N;
        let expected_z = FRAC_PI_4.sin() * mag;
        assert!((wind.gust_phase_rad - phase).abs() < 1e-5);
        assert!((wind.current_wind_force.x - expected_x).abs() < 1e-4);
        assert!((wind.current_wind_force.y - expected_y).abs() < 1e-4);
        assert!((wind.current_wind_force.z - expected_z).abs() < 1e-4);
        assert_eq!(spring_multipliers(&wind), (0.8, 0.75));

        // Non-default gust_interval (1.0 -> interval_scale=1.75) and gust_peak (0.25)
        let mut custom = WindPhysicsState {
            enabled: true,
            direction_rad: 0.0,
            speed: UnitFloat::clamped(0.1),
            gust_strength: UnitFloat::clamped(0.5),
            gust_peak: UnitFloat::clamped(0.25),
            gust_interval: UnitFloat::ONE,
            ..WindPhysicsState::default()
        };
        let mut rng_c = RngState::new(3);
        let mut rng_cr = rng_c;
        tick(&mut custom, &mut rng_c, 0.5);
        let exp_phase = (TAU * (GUST_FREQ_HZ / 1.75) * 0.5).rem_euclid(TAU);
        assert!((custom.gust_phase_rad - exp_phase).abs() < 1e-5);
        let exp_wave = f32::midpoint(1.0, exp_phase.sin()) * 0.5;
        let exp_jit = (rng_cr.next_unit_f32() - 0.5) * 0.1 * 0.5;
        let exp_fx = (0.5_f32.mul_add(exp_wave, 0.1) + exp_jit) * MAX_WIND_FORCE_N;
        assert!((custom.current_wind_force.x - exp_fx).abs() < 1e-4);
    }
}
