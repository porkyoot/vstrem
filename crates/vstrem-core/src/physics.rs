//! Pure damped spring solvers (`Spring1D`, `SpringVec3`) and CIELAB exponential smoothing.

use glam::Vec3;
use vstrem_tokens::LabColor;

/// 1D unconditionally stable damped harmonic spring (implicit Euler integration).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring1D {
    /// Current spring position.
    pub value: f32,
    /// Current spring velocity.
    pub velocity: f32,
    /// Spring stiffness `k > 0`.
    pub stiffness: f32,
    /// Damping ratio `zeta > 0` (`1.0` = critically damped).
    pub damping_ratio: f32,
}

impl Spring1D {
    /// Creates a new 1D spring at `initial` with zero velocity.
    #[must_use]
    pub const fn new(initial: f32, stiffness: f32, damping_ratio: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            stiffness,
            damping_ratio,
        }
    }

    /// Advances the spring toward `target` over `dt_ms` milliseconds.
    ///
    /// Unconditionally stable for any finite `dt_ms >= 0.0`. When `reduced_motion`
    /// is `true`, snaps directly to `target` with zero velocity.
    #[must_use]
    pub fn step(self, target: f32, dt_ms: f32, reduced_motion: bool) -> Self {
        if !target.is_finite() || !self.value.is_finite() || !self.velocity.is_finite() {
            return Self {
                velocity: 0.0,
                ..self
            };
        }
        if reduced_motion {
            return Self {
                value: target,
                velocity: 0.0,
                ..self
            };
        }
        if !dt_ms.is_finite() || dt_ms <= 0.0 {
            return self;
        }
        let seconds = (dt_ms * 0.001).min(1_000.0);
        let k = self.stiffness.clamp(0.01, 10_000.0);
        let zeta = self.damping_ratio.clamp(0.05, 10.0);
        let c = 2.0 * zeta * k.sqrt();
        let denom = (seconds * seconds).mul_add(k, seconds.mul_add(c, 1.0));
        let velocity = (seconds * k).mul_add(-(self.value - target), self.velocity) / denom;
        let position = seconds.mul_add(velocity, self.value);
        Self {
            value: position,
            velocity,
            stiffness: k,
            damping_ratio: zeta,
        }
    }
}

/// 3D unconditionally stable damped harmonic spring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringVec3 {
    /// Current 3D spring position.
    pub value: Vec3,
    /// Current 3D spring velocity.
    pub velocity: Vec3,
    /// Spring stiffness `k > 0`.
    pub stiffness: f32,
    /// Damping ratio `zeta > 0`.
    pub damping_ratio: f32,
}

impl SpringVec3 {
    /// Creates a new 3D spring at `initial` with zero velocity.
    #[must_use]
    pub const fn new(initial: Vec3, stiffness: f32, damping_ratio: f32) -> Self {
        Self {
            value: initial,
            velocity: Vec3::ZERO,
            stiffness,
            damping_ratio,
        }
    }

    /// Advances the 3D spring toward `target` over `dt_ms` milliseconds.
    #[must_use]
    pub fn step(self, target: Vec3, dt_ms: f32, reduced_motion: bool) -> Self {
        let sx = Spring1D {
            value: self.value.x,
            velocity: self.velocity.x,
            stiffness: self.stiffness,
            damping_ratio: self.damping_ratio,
        }
        .step(target.x, dt_ms, reduced_motion);
        let sy = Spring1D {
            value: self.value.y,
            velocity: self.velocity.y,
            stiffness: self.stiffness,
            damping_ratio: self.damping_ratio,
        }
        .step(target.y, dt_ms, reduced_motion);
        let sz = Spring1D {
            value: self.value.z,
            velocity: self.velocity.z,
            stiffness: self.stiffness,
            damping_ratio: self.damping_ratio,
        }
        .step(target.z, dt_ms, reduced_motion);
        Self {
            value: Vec3::new(sx.value, sy.value, sz.value),
            velocity: Vec3::new(sx.velocity, sy.velocity, sz.velocity),
            stiffness: sx.stiffness,
            damping_ratio: sx.damping_ratio,
        }
    }
}

/// Perceptually uniform exponential smoothing in CIELAB `L*a*b*` space.
#[must_use]
pub fn smooth_lab(current: LabColor, target: LabColor, dt_ms: f32, half_life_ms: f32) -> LabColor {
    if !dt_ms.is_finite() || dt_ms <= 0.0 {
        return current;
    }
    if !half_life_ms.is_finite() || half_life_ms <= 0.0 {
        return target;
    }
    let alpha = (1.0 - (-core::f32::consts::LN_2 * (dt_ms / half_life_ms)).exp()).clamp(0.0, 1.0);
    let l = (target.l() - current.l())
        .mul_add(alpha, current.l())
        .clamp(0.0, 100.0);
    let a = (target.a() - current.a()).mul_add(alpha, current.a());
    let b = (target.b() - current.b()).mul_add(alpha, current.b());
    LabColor::new(l, a, b).unwrap_or(current)
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use vstrem_tokens::{LabColor, TokenError};

    use super::{Spring1D, SpringVec3, smooth_lab};

    #[test]
    fn spring_1d_exact_step_reduced_motion_and_guards() {
        // Exact single-step check with zeta=0.5 kills dt_ms*0.001 and 2.0*zeta*k.sqrt() mutations.
        let one = Spring1D::new(0.0, 100.0, 0.5).step(1.0, 100.0, false);
        // seconds=0.1, k=100, c=10, denom=1+1+1=3, vel=10/3, pos=1/3
        assert!((one.velocity - (10.0 / 3.0)).abs() < 1e-5);
        assert!((one.value - (1.0 / 3.0)).abs() < 1e-5);

        let moving = Spring1D {
            value: 1.0,
            velocity: 7.0,
            stiffness: 100.0,
            damping_ratio: 1.0,
        };
        let snapped = moving.step(42.0, 16.0, true);
        assert!((snapped.value - 42.0).abs() < f32::EPSILON);
        assert!((snapped.velocity).abs() < f32::EPSILON);

        let bad_target = moving.step(f32::NAN, 16.0, false);
        assert!((bad_target.velocity).abs() < f32::EPSILON);
        let bad_vel = Spring1D {
            velocity: f32::NAN,
            ..moving
        }
        .step(1.0, 16.0, false);
        assert!((bad_vel.velocity).abs() < f32::EPSILON);

        let nan_dt = moving.step(10.0, f32::NAN, false);
        assert_eq!(nan_dt, moving);
        let zero_dt = moving.step(10.0, 0.0, false);
        assert_eq!(zero_dt, moving);
    }

    #[test]
    fn spring_vec3_converges_for_large_dt_without_nan() {
        let mut s = SpringVec3::new(Vec3::ZERO, 120.0, 1.0);
        let target = Vec3::new(2.0, -3.0, 5.0);
        let big = s.step(target, 100_000.0, false);
        assert!(big.value.is_finite() && big.velocity.is_finite());
        assert!((big.value - target).length() < 0.1);
        for _ in 0..150 {
            s = s.step(target, 16.0, false);
        }
        assert!((s.value - target).length() < 0.05);
    }

    #[test]
    fn smooth_lab_exact_half_life_and_guards() -> Result<(), TokenError> {
        let a = LabColor::new(20.0, -40.0, 10.0)?;
        let b = LabColor::new(80.0, 40.0, 50.0)?;
        let quarter = smooth_lab(a, b, 100.0, 200.0);
        let expected_alpha = 1.0 - (-core::f32::consts::LN_2 * 0.5).exp();
        assert!((quarter.l() - (60.0_f32.mul_add(expected_alpha, 20.0))).abs() < 1e-4);

        assert_eq!(smooth_lab(a, b, 0.0, 200.0), a);
        assert_eq!(smooth_lab(a, b, f32::INFINITY, 200.0), a);
        assert_eq!(smooth_lab(a, b, 16.0, 0.0), b);
        assert_eq!(smooth_lab(a, b, 16.0, f32::INFINITY), b);
        Ok(())
    }
}
