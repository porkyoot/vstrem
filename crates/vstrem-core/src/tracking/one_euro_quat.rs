//! Pure deterministic 1€ (One-Euro) adaptive low-pass filter for unit quaternions (`Quat`).

use glam::Quat;

use super::one_euro::{OneEuroParams, dt_seconds, smoothing_alpha};

const QUAT_EPS_SQ: f32 = 1.0 / 1_048_576.0;

/// Pure 1€ adaptive low-pass filter for unit quaternions with hemisphere-consistent slerp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OneEuroQuat {
    params: OneEuroParams,
    q_prev: Quat,
    speed_prev: f32,
    last_ms: Option<u64>,
}

impl OneEuroQuat {
    /// Creates a new uninitialized quaternion 1€ filter.
    #[must_use]
    pub const fn new(params: OneEuroParams) -> Self {
        Self {
            params,
            q_prev: Quat::IDENTITY,
            speed_prev: 0.0,
            last_ms: None,
        }
    }

    /// Filters a quaternion at timestamp `now_ms`, rejecting non-finite or zero-length inputs
    /// by holding the last valid unit quaternion.
    pub fn filter(&mut self, value: Quat, now_ms: u64) -> Quat {
        if !value.is_finite() || value.length_squared() <= QUAT_EPS_SQ {
            return self.q_prev;
        }
        let q = value.normalize();
        let Some(prev_ms) = self.last_ms else {
            self.q_prev = q;
            self.speed_prev = 0.0;
            self.last_ms = Some(now_ms);
            return q;
        };
        let Some(dt_s) = dt_seconds(prev_ms, now_ms) else {
            return self.q_prev;
        };
        let q_aligned = if self.q_prev.dot(q) < 0.0 { -q } else { q };
        let dot = self.q_prev.dot(q_aligned).clamp(-1.0, 1.0);
        let angle_rad = 2.0 * dot.acos();
        let speed = angle_rad / dt_s;
        let a_d = smoothing_alpha(dt_s, self.params.d_cutoff);
        let speed_hat = (speed - self.speed_prev).mul_add(a_d, self.speed_prev);
        let cutoff = self
            .params
            .beta
            .mul_add(speed_hat.abs(), self.params.min_cutoff);
        let a = smoothing_alpha(dt_s, cutoff);
        let q_hat = self.q_prev.slerp(q_aligned, a).normalize();
        self.q_prev = q_hat;
        self.speed_prev = speed_hat;
        self.last_ms = Some(now_ms);
        q_hat
    }
}

#[cfg(test)]
mod tests {
    use glam::Quat;

    use super::{OneEuroParams, OneEuroQuat};

    #[test]
    fn quat_filter_holds_on_degenerate_and_maintains_hemisphere() {
        let mut qf = OneEuroQuat::new(OneEuroParams::new(1.0, 0.05, 1.0));
        assert_eq!(
            qf.filter(Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0), 0),
            Quat::IDENTITY
        );
        let q0 = Quat::from_rotation_y(0.2).normalize();
        assert!((qf.filter(q0, 10) - q0).length() < 1e-6);
        assert!((qf.filter(Quat::from_rotation_y(0.9), 10) - q0).length() < 1e-6);
        let out = qf.filter(-Quat::from_rotation_y(0.6).normalize(), 43);
        assert!(out.is_normalized() && out.dot(q0) > 0.0);
        assert!((qf.filter(Quat::from_xyzw(0.0, 0.0, 0.0, 0.0), 80) - out).length() < 1e-6);
    }
}
