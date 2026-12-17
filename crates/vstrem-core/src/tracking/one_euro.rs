//! Pure deterministic 1€ (One-Euro) adaptive low-pass filters for `f32`, `Vec3`, and `Quat`.
//!
//! Zero I/O, zero `async`, zero system clock calls: timestamps enter solely as `now_ms: u64`.

use core::f32::consts::TAU;

use glam::Vec3;

const MIN_CUTOFF_FLOOR: f32 = 0.01;
const MAX_CUTOFF_CEIL: f32 = 120.0;
const MAX_BETA: f32 = 10.0;
const MAX_DT_MS: u64 = 10_000;

/// Tuning parameters for the 1€ adaptive low-pass filter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OneEuroParams {
    /// Minimum cutoff frequency in Hz (lower = smoother at rest).
    pub min_cutoff: f32,
    /// Speed coefficient (higher = lower lag during fast motion).
    pub beta: f32,
    /// Derivative cutoff frequency in Hz.
    pub d_cutoff: f32,
}

impl Default for OneEuroParams {
    fn default() -> Self {
        Self {
            min_cutoff: 1.0,
            beta: 0.007,
            d_cutoff: 1.0,
        }
    }
}

impl OneEuroParams {
    /// Creates sanitized 1€ filter parameters, clamping non-finite or out-of-range values.
    #[must_use]
    pub const fn new(min_cutoff: f32, beta: f32, d_cutoff: f32) -> Self {
        let mc = if min_cutoff.is_finite() {
            min_cutoff.clamp(MIN_CUTOFF_FLOOR, MAX_CUTOFF_CEIL)
        } else {
            1.0
        };
        let b = if beta.is_finite() {
            beta.clamp(0.0, MAX_BETA)
        } else {
            0.007
        };
        let dc = if d_cutoff.is_finite() {
            d_cutoff.clamp(MIN_CUTOFF_FLOOR, MAX_CUTOFF_CEIL)
        } else {
            1.0
        };
        Self {
            min_cutoff: mc,
            beta: b,
            d_cutoff: dc,
        }
    }
}

pub(super) fn dt_seconds(prev_ms: u64, now_ms: u64) -> Option<f32> {
    let dt_ms = now_ms.saturating_sub(prev_ms);
    if dt_ms == 0 {
        return None;
    }
    let clamped = u16::try_from(dt_ms.min(MAX_DT_MS)).unwrap_or(10_000);
    Some(f32::from(clamped) * 0.001)
}

pub(super) fn smoothing_alpha(dt_s: f32, cutoff_hz: f32) -> f32 {
    let tau = 1.0 / (TAU * cutoff_hz.max(MIN_CUTOFF_FLOOR));
    (dt_s / (dt_s + tau)).clamp(0.0, 1.0)
}

/// Pure 1€ adaptive low-pass filter for scalar `f32` signals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OneEuroScalar {
    params: OneEuroParams,
    x_prev: f32,
    dx_prev: f32,
    last_ms: Option<u64>,
}

impl OneEuroScalar {
    /// Creates a new uninitialized scalar 1€ filter.
    #[must_use]
    pub const fn new(params: OneEuroParams) -> Self {
        Self {
            params,
            x_prev: 0.0,
            dx_prev: 0.0,
            last_ms: None,
        }
    }

    /// Returns the last filtered value (`0.0` before any valid sample).
    #[must_use]
    pub const fn last_value(&self) -> f32 {
        self.x_prev
    }

    /// Filters a new scalar sample at monotonic timestamp `now_ms`.
    /// Rejects `NaN`/`Inf` by holding the last valid state.
    pub fn filter(&mut self, value: f32, now_ms: u64) -> f32 {
        if !value.is_finite() {
            return self.x_prev;
        }
        let Some(prev_ms) = self.last_ms else {
            self.x_prev = value;
            self.dx_prev = 0.0;
            self.last_ms = Some(now_ms);
            return value;
        };
        let Some(dt_s) = dt_seconds(prev_ms, now_ms) else {
            return self.x_prev;
        };
        let dx = (value - self.x_prev) / dt_s;
        let a_d = smoothing_alpha(dt_s, self.params.d_cutoff);
        let dx_hat = (dx - self.dx_prev).mul_add(a_d, self.dx_prev);
        let cutoff = self
            .params
            .beta
            .mul_add(dx_hat.abs(), self.params.min_cutoff);
        let a = smoothing_alpha(dt_s, cutoff);
        let x_hat = (value - self.x_prev).mul_add(a, self.x_prev);
        self.x_prev = x_hat;
        self.dx_prev = dx_hat;
        self.last_ms = Some(now_ms);
        x_hat
    }
}

/// Pure 1€ adaptive low-pass filter for 3D translation vectors (`Vec3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OneEuroVec3 {
    x: OneEuroScalar,
    y: OneEuroScalar,
    z: OneEuroScalar,
}

impl OneEuroVec3 {
    /// Creates a new uninitialized `Vec3` 1€ filter.
    #[must_use]
    pub const fn new(params: OneEuroParams) -> Self {
        Self {
            x: OneEuroScalar::new(params),
            y: OneEuroScalar::new(params),
            z: OneEuroScalar::new(params),
        }
    }

    /// Filters a 3D vector at timestamp `now_ms`, holding last valid state on non-finite input.
    pub fn filter(&mut self, value: Vec3, now_ms: u64) -> Vec3 {
        if !value.is_finite() {
            return Vec3::new(
                self.x.last_value(),
                self.y.last_value(),
                self.z.last_value(),
            );
        }
        Vec3::new(
            self.x.filter(value.x, now_ms),
            self.y.filter(value.y, now_ms),
            self.z.filter(value.z, now_ms),
        )
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{OneEuroParams, OneEuroScalar, OneEuroVec3};

    #[test]
    fn scalar_and_vec3_filters_hold_state_on_nan_or_zero_dt() {
        let p = OneEuroParams::new(f32::NAN, f32::INFINITY, -5.0);
        assert!(
            (p.min_cutoff - 1.0).abs() < f32::EPSILON && (p.d_cutoff - 0.01).abs() < f32::EPSILON
        );
        let mut f = OneEuroScalar::new(OneEuroParams::default());
        assert!((f.filter(f32::NAN, 0)).abs() < f32::EPSILON);
        assert!((f.filter(1.0, 10) - 1.0).abs() < 1e-6 && (f.filter(5.0, 10) - 1.0).abs() < 1e-6);
        let s = f.filter(2.0, 43);
        assert!(s > 1.0 && s < 2.0 && (f.filter(f32::INFINITY, 76) - s).abs() < 1e-6);

        let mut vf = OneEuroVec3::new(OneEuroParams::default());
        let v0 = vf.filter(Vec3::new(1.0, -2.0, 3.0), 10);
        assert_eq!(vf.filter(Vec3::new(f32::NAN, 0.0, 0.0), 20), v0);
        let v1 = vf.filter(Vec3::new(2.0, -1.0, 4.0), 43);
        assert!(v1.x > 1.0 && v1.x < 2.0 && v1.y > -2.0 && v1.y < -1.0 && v1.z > 3.0 && v1.z < 4.0);
    }
}
