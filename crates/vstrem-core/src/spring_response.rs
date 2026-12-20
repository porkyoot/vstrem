//! Analytical second-order damped harmonic oscillator step response (`0.0 -> 1.0`).
//!
//! Pure, deterministic, zero-allocation evaluation of M3 Expressive spring physics
//! shared by animation curves and the `SpringSpeedCurveEditor` UI organism.

const MIN_STIFFNESS: f32 = 1.0;
const MIN_DAMPING: f32 = 0.05;
const MAX_DAMPING: f32 = 4.0;

/// Evaluates the exact unit step response `x(t)` of a mass-spring-damper system at `t_s` seconds.
///
/// The system starts at rest (`x(0) = 0`, `x'(0) = 0`) and converges toward `1.0`:
/// - `damping < 1.0`: underdamped (overshoots `1.0`, matching M3E spatial springs).
/// - `damping == 1.0`: critically damped (fastest settling without overshoot).
/// - `damping > 1.0`: overdamped (monotonic exponential approach).
///
/// Returns `0.0` for `t_s <= 0.0` or non-finite inputs.
#[must_use]
fn evaluate_step_response(stiffness: f32, damping: f32, t_s: f32) -> f32 {
    if !stiffness.is_finite() || !damping.is_finite() || !t_s.is_finite() || t_s <= 0.0 {
        return 0.0;
    }
    let omega_n = stiffness.max(MIN_STIFFNESS).sqrt();
    let zeta = damping.clamp(MIN_DAMPING, MAX_DAMPING);
    let wt = omega_n * t_s;

    let raw = if zeta < 1.0 {
        let root = 1.0_f32.mul_add(1.0, -(zeta * zeta)).sqrt();
        let omega_d = omega_n * root;
        let decay = (-zeta * wt).exp();
        let phase = omega_d * t_s;
        decay.mul_add(-(zeta / root).mul_add(phase.sin(), phase.cos()), 1.0)
    } else if zeta > 1.0 {
        let s = zeta.mul_add(zeta, -1.0).sqrt();
        let r1 = -omega_n * (zeta - s);
        let r2 = -omega_n * (zeta + s);
        let num = r2.mul_add((r1 * t_s).exp(), -(r1 * (r2 * t_s).exp()));
        1.0 - num / (r2 - r1)
    } else {
        (-wt).exp().mul_add(-(1.0 + wt), 1.0)
    };

    if raw.is_finite() { raw } else { 1.0 }
}

/// Evaluates [`evaluate_step_response`] at `out.len()` evenly spaced samples over `[0.0, duration_s]`.
pub fn sample_step_curve(stiffness: f32, damping: f32, duration_s: f32, out: &mut [f32]) {
    if out.len() <= 1 {
        out.fill(0.0);
        return;
    }
    let denom = out.len() - 1;
    let denom_f = f32::from(u16::try_from(denom).unwrap_or(u16::MAX));
    for (idx, slot) in out.iter_mut().enumerate() {
        let idx_f = f32::from(u16::try_from(idx).unwrap_or(u16::MAX));
        let t = (idx_f / denom_f) * duration_s;
        *slot = evaluate_step_response(stiffness, damping, t);
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{evaluate_step_response, sample_step_curve};

    #[test]
    fn step_response_handles_all_damping_regimes_and_invalid_inputs() {
        assert!((evaluate_step_response(320.0, 0.76, 0.0)).abs() < f32::EPSILON);
        assert!((evaluate_step_response(320.0, 0.76, -0.5)).abs() < f32::EPSILON);
        assert!((evaluate_step_response(f32::NAN, 0.76, 0.1)).abs() < f32::EPSILON);
        assert!((evaluate_step_response(320.0, f32::INFINITY, 0.1)).abs() < f32::EPSILON);
        assert!((evaluate_step_response(320.0, 0.76, f32::NAN)).abs() < f32::EPSILON);

        // Underdamped overshoots above 1.0 then settles near 1.0.
        let mut samples = [0.0_f32; 64];
        sample_step_curve(320.0, 0.5, 0.8, &mut samples);
        let max_val = samples.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(max_val > 1.12, "expected overshoot > 1.12, got {max_val}");
        assert!((samples[63] - 1.0).abs() < 0.02);

        // Critically damped reaches near 1.0 monotonically without overshoot.
        let mut crit = [0.0_f32; 32];
        sample_step_curve(400.0, 1.0, 0.8, &mut crit);
        assert!(crit.iter().all(|&v| v <= 1.0001));
        assert!(crit.windows(2).all(|w| w[1] >= w[0] - 1e-6));
        assert!((crit[31] - 1.0).abs() < 1e-4);

        // Overdamped approaches 1.0 monotonically without overshoot.
        let mut over = [0.0_f32; 32];
        sample_step_curve(400.0, 1.8, 1.5, &mut over);
        assert!(over.iter().all(|&v| v <= 1.0001));
        assert!(over.windows(2).all(|w| w[1] >= w[0] - 1e-6));
        assert!((over[31] - 1.0).abs() < 0.02);
    }

    #[test]
    fn step_response_matches_closed_form_and_edge_cases() {
        // Exact analytical values for underdamped (zeta=0.5), critical (zeta=1.0), and overdamped (zeta=2.0).
        // k=100 => omega_n=10, t=0.1 => wt=1.0.
        let u_exact = evaluate_step_response(100.0, 0.5, 0.1);
        let root_u = (0.75_f32).sqrt();
        let expected_u = (-0.5_f32)
            .exp()
            .mul_add(-(0.5 / root_u).mul_add(root_u.sin(), root_u.cos()), 1.0);
        assert!(
            (u_exact - expected_u).abs() < 1e-5,
            "u={u_exact} exp={expected_u}"
        );

        let c_exact = evaluate_step_response(100.0, 1.0, 0.1);
        let expected_c = (-1.0_f32).exp().mul_add(-2.0, 1.0);
        assert!(
            (c_exact - expected_c).abs() < 1e-5,
            "c={c_exact} exp={expected_c}"
        );

        let o_exact = evaluate_step_response(100.0, 2.0, 0.1);
        let s = (3.0_f32).sqrt();
        let r1 = -10.0 * (2.0 - s);
        let r2 = -10.0 * (2.0 + s);
        let expected_o = 1.0 - r1.mul_add(-(r2 * 0.1).exp(), r2 * (r1 * 0.1).exp()) / (r2 - r1);
        assert!(
            (o_exact - expected_o).abs() < 1e-5,
            "o={o_exact} exp={expected_o}"
        );

        // Edge cases for sample_step_curve (empty, 1-element, non-positive/NaN duration, duration=2.0).
        let mut empty: [f32; 0] = [];
        sample_step_curve(320.0, 0.8, 0.6, &mut empty);
        let mut one = [1.0_f32; 1];
        sample_step_curve(320.0, 0.8, 0.6, &mut one);
        assert!((one[0]).abs() < f32::EPSILON);
        let mut bad_dur = [1.0_f32; 4];
        sample_step_curve(320.0, 0.8, 0.0, &mut bad_dur);
        assert!(bad_dur.iter().all(|&v| v.abs() < f32::EPSILON));
        bad_dur.fill(1.0);
        sample_step_curve(320.0, 0.8, f32::NAN, &mut bad_dur);
        assert!(bad_dur.iter().all(|&v| v.abs() < f32::EPSILON));
        let mut two_sec = [0.0_f32; 3];
        sample_step_curve(100.0, 1.0, 0.2, &mut two_sec);
        assert!((two_sec[1] - expected_c).abs() < 1e-5);
        assert!(two_sec[2] > two_sec[1]);
    }

    proptest! {
        #[test]
        fn response_is_finite_bounded_and_converges(
            stiffness in 50.0_f32..900.0,
            damping in 0.2_f32..2.5,
        ) {
            let mut buf = [0.0_f32; 48];
            sample_step_curve(stiffness, damping, 2.5, &mut buf);
            prop_assert!((buf[0]).abs() < f32::EPSILON);
            for &v in &buf {
                prop_assert!(v.is_finite());
                prop_assert!((-0.01..=1.6).contains(&v), "out of bounds: {v}");
            }
            // High damping never overshoots.
            if damping >= 1.0 {
                for &v in &buf {
                    prop_assert!(v <= 1.0005, "overshoot with damping {damping}: {v}");
                }
            }
        }
    }
}
