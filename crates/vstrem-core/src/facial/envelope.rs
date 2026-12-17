//! Pure asymmetric attack/release envelope filtering and dual-threshold snap-to-extremes shaping.

use vstrem_domain::UnitFloat;

/// Asymmetric attack/release exponential time constants in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvelopeTau {
    /// Attack time constant in ms (used when `target > current`, e.g. `15.0` ms for blinks).
    pub attack_ms: f32,
    /// Release time constant in ms (used when `target <= current`, e.g. `55.0` ms for blinks).
    pub release_ms: f32,
}

/// Applies an asymmetric exponential attack/release envelope step over `dt_ms` milliseconds.
#[must_use]
pub fn asymmetric_envelope(current: f32, target: f32, dt_ms: u32, tau: EnvelopeTau) -> f32 {
    if !current.is_finite() || !target.is_finite() {
        return 0.0;
    }
    let cur = current.clamp(0.0, 1.0);
    let tgt = target.clamp(0.0, 1.0);
    if dt_ms == 0 {
        return cur;
    }
    let tau_ms = if cur.total_cmp(&tgt).is_lt() {
        tau.attack_ms
    } else {
        tau.release_ms
    };
    if !tau_ms.is_finite() || tau_ms <= 0.0 {
        return tgt;
    }
    let dt = f32::from(u16::try_from(dt_ms.min(60_000)).unwrap_or(60_000));
    let alpha = (1.0 - (-dt / tau_ms).exp()).clamp(0.0, 1.0);
    (tgt - cur).mul_add(alpha, cur).clamp(0.0, 1.0)
}

/// Dual-threshold snap shaper: values `<= low_snap` snap to `0.0`, values `>= high_snap` snap
/// to `1.0`, and intermediate values map smoothly across `[0.0, 1.0]`.
#[must_use]
pub fn snap_unit_weight(raw: f32, low_snap: f32, high_snap: f32) -> UnitFloat {
    if !raw.is_finite() {
        return UnitFloat::ZERO;
    }
    let lo = if low_snap.is_finite() {
        low_snap.clamp(0.0, 0.45)
    } else {
        0.0
    };
    let hi = if high_snap.is_finite() {
        high_snap.clamp(lo + 0.05, 1.0)
    } else {
        1.0
    };
    if raw <= lo {
        return UnitFloat::ZERO;
    }
    if raw >= hi {
        return UnitFloat::ONE;
    }
    UnitFloat::clamped((raw - lo) / (hi - lo))
}

#[cfg(test)]
mod tests {
    use vstrem_domain::UnitFloat;

    use super::{EnvelopeTau, asymmetric_envelope, snap_unit_weight};

    #[test]
    fn envelope_and_snap_handle_edge_cases_and_monotonicity() {
        let tau = EnvelopeTau {
            attack_ms: 15.0,
            release_ms: 55.0,
        };
        assert!((asymmetric_envelope(f32::NAN, 1.0, 16, tau)).abs() < f32::EPSILON);
        assert!((asymmetric_envelope(0.3, 1.0, 0, tau) - 0.3).abs() < 1e-6);
        assert!(
            (asymmetric_envelope(
                0.2,
                0.9,
                16,
                EnvelopeTau {
                    attack_ms: 0.0,
                    release_ms: 0.0,
                },
            ) - 0.9)
                .abs()
                < 1e-6
        );
        let up = asymmetric_envelope(0.0, 1.0, 15, tau);
        let down = asymmetric_envelope(1.0, 0.0, 15, tau);
        assert!(up > 0.6 && (1.0 - down) < up);

        assert_eq!(snap_unit_weight(f32::NAN, 0.1, 0.9), UnitFloat::ZERO);
        assert_eq!(snap_unit_weight(0.1, 0.1, 0.9), UnitFloat::ZERO);
        assert_eq!(snap_unit_weight(0.9, 0.1, 0.9), UnitFloat::ONE);
        assert!((snap_unit_weight(0.5, 0.1, 0.9).get() - 0.5).abs() < 1e-5);
        assert!((snap_unit_weight(0.5, f32::NAN, f32::INFINITY).get() - 0.5).abs() < 1e-5);
    }
}
