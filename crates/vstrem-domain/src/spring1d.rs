//! Deterministic 1D damped harmonic spring (`Spring1D`) for M3 Expressive UI morphing.

use serde::{Deserialize, Serialize};
use vstrem_tokens::SpringSpec;

const SUBSTEP_S: f32 = 1.0 / 240.0;
const MAX_DT_S: f32 = 0.05;
const SETTLE_POS_EPS: f32 = 1e-3;
const SETTLE_VEL_EPS: f32 = 1e-3;

/// Pure 1D mass-spring-damper state driven by a [`SpringSpec`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spring1D {
    position: f32,
    velocity: f32,
    target: f32,
    spec: SpringSpec,
}

impl Spring1D {
    /// Creates a settled [`Spring1D`] at `initial` with the given [`SpringSpec`].
    #[must_use]
    pub const fn new(initial: f32, spec: SpringSpec) -> Self {
        let safe = if initial.is_finite() { initial } else { 0.0 };
        Self {
            position: safe,
            velocity: 0.0,
            target: safe,
            spec,
        }
    }

    /// Creates a [`Spring1D`] from explicit position, velocity, target, and [`SpringSpec`].
    #[must_use]
    pub const fn from_state(position: f32, velocity: f32, target: f32, spec: SpringSpec) -> Self {
        let safe_pos = if position.is_finite() { position } else { 0.0 };
        let safe_vel = if velocity.is_finite() { velocity } else { 0.0 };
        let safe_tgt = if target.is_finite() { target } else { safe_pos };
        Self {
            position: safe_pos,
            velocity: safe_vel,
            target: safe_tgt,
            spec,
        }
    }

    /// Sets a new equilibrium target without resetting current velocity.
    pub const fn set_target(&mut self, target: f32) {
        if target.is_finite() {
            self.target = target;
        }
    }

    /// Returns the current spring target.
    #[must_use]
    pub const fn target(&self) -> f32 {
        self.target
    }

    /// Returns the current spring position.
    #[must_use]
    pub const fn value(&self) -> f32 {
        self.position
    }

    /// Returns the current spring velocity.
    #[must_use]
    pub const fn velocity(&self) -> f32 {
        self.velocity
    }

    /// Returns `true` when position and velocity are within equilibrium tolerance of `target`.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        (self.position - self.target).abs() <= SETTLE_POS_EPS
            && self.velocity.abs() <= SETTLE_VEL_EPS
    }

    /// Advances the spring by `dt_s` seconds using fixed-substep semi-implicit Euler integration.
    pub fn step(&mut self, dt_s: f32) {
        if !dt_s.is_finite() || dt_s <= 0.0 {
            return;
        }
        let clamped_dt = dt_s.min(MAX_DT_S);
        let k = self.spec.stiffness.clamp(1.0, 2000.0);
        let zeta = self.spec.damping_ratio.clamp(0.05, 4.0);
        let c = 2.0 * zeta * k.sqrt();
        let steps =
            vstrem_tokens::f32_to_u32_round_clamped((clamped_dt / SUBSTEP_S).ceil(), 12).max(1);
        let h = clamped_dt / f32::from(u8::try_from(steps).unwrap_or(12));

        for _ in 0..steps {
            let accel = (-k).mul_add(self.position - self.target, -(c * self.velocity));
            self.velocity = accel.mul_add(h, self.velocity);
            self.position = self.velocity.mul_add(h, self.position);
        }

        if self.is_settled() {
            self.position = self.target;
            self.velocity = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use vstrem_tokens::SpringSpec;

    use super::Spring1D;

    const FAST: SpringSpec = SpringSpec {
        stiffness: 420.0,
        damping_ratio: 0.76,
        allow_overshoot: true,
    };

    #[test]
    fn spring_converges_overshoots_when_underdamped_and_ignores_invalid_inputs() {
        let mut s = Spring1D::new(0.0, FAST);
        assert!(s.is_settled());
        assert!((s.value()).abs() < f32::EPSILON);
        assert!((s.velocity()).abs() < f32::EPSILON);
        assert!((s.target()).abs() < f32::EPSILON);

        let bad = Spring1D::new(f32::NAN, FAST);
        assert!((bad.value()).abs() < f32::EPSILON);

        s.set_target(f32::INFINITY);
        assert!((s.target()).abs() < f32::EPSILON);

        s.set_target(1.0);
        assert!((s.target() - 1.0).abs() < f32::EPSILON);
        assert!(!s.is_settled());
        s.step(0.0);
        s.step(-0.1);
        s.step(f32::NAN);
        assert!((s.value()).abs() < f32::EPSILON);

        let mut peak = 0.0_f32;
        for _ in 0..120 {
            s.step(1.0 / 60.0);
            peak = peak.max(s.value());
        }
        assert!(peak > 1.01, "underdamped spring should overshoot: {peak}");
        assert!(s.is_settled());
        assert!((s.value() - 1.0).abs() < f32::EPSILON);
        assert!((s.velocity()).abs() < f32::EPSILON);
    }

    #[test]
    fn critically_damped_spring_converges_without_overshoot_and_respects_dt_clamp() {
        let crit = SpringSpec {
            stiffness: 500.0,
            damping_ratio: 1.0,
            allow_overshoot: false,
        };
        let mut s = Spring1D::new(0.0, crit);
        s.set_target(1.0);
        // Single large dt is clamped to 0.05s and moves smoothly without exploding.
        s.step(10.0);
        assert!(s.value() > 0.2 && s.value() < 0.95);
        assert!(s.velocity() > 0.0);
        for _ in 0..80 {
            s.step(1.0 / 60.0);
            assert!(s.value() <= 1.001);
        }
        assert!(s.is_settled());
    }

    proptest! {
        #[test]
        fn multi_tick_spring_stays_finite_and_converges(
            stiffness in 50.0_f32..900.0,
            damping in 0.3_f32..2.0,
            target in 0.0_f32..1.0,
            dt_s in 0.004_f32..0.033,
        ) {
            let spec = SpringSpec {
                stiffness,
                damping_ratio: damping,
                allow_overshoot: damping < 1.0,
            };
            let mut s = Spring1D::new(0.0, spec);
            s.set_target(target);
            for _ in 0..300 {
                s.step(dt_s);
                prop_assert!(s.value().is_finite());
                prop_assert!(s.velocity().is_finite());
                prop_assert!(s.value() >= -0.6 && s.value() <= 1.6);
            }
            prop_assert!((s.value() - target).abs() < 0.05);
        }
    }
}
