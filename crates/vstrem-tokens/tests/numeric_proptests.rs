//! Property-based and boundary tests for IEEE-754 `O(1)` numeric conversions.

use proptest::prelude::*;
use vstrem_tokens::{
    f32_to_u8_round, f32_to_u32_round_clamped, f32_to_u32_trunc, f32_to_usize_round_clamped,
    f64_to_f32,
};

#[test]
fn special_values_and_high_range_are_exact() {
    assert_eq!(f32_to_u32_trunc(f32::NAN), 0);
    assert_eq!(f32_to_u32_trunc(-0.0), 0);
    assert_eq!(f32_to_u32_trunc(-42.5), 0);
    assert_eq!(f32_to_u32_trunc(f32::NEG_INFINITY), 0);
    assert_eq!(f32_to_u32_trunc(f32::INFINITY), u32::MAX);
    assert_eq!(f32_to_u32_trunc(1.0), 1);
    assert_eq!(f32_to_u32_trunc(100_000.75), 100_000);
    assert_eq!(f32_to_u32_trunc(4_294_967_040.0), 4_294_967_040);
    assert_eq!(f32_to_u32_trunc(4_294_967_296.0), u32::MAX);

    assert_eq!(f32_to_u32_round_clamped(f32::NAN, 100), 0);
    assert_eq!(f32_to_u32_round_clamped(0.499_999_97, 100), 0);
    assert_eq!(f32_to_u32_round_clamped(0.5, 100), 1);
    assert_eq!(f32_to_u32_round_clamped(2.5, 100), 3);
    assert_eq!(f32_to_u32_round_clamped(100_000.0, u32::MAX), 100_000);
    assert_eq!(f32_to_u32_round_clamped(f32::INFINITY, 500), 500);

    assert_eq!(f32_to_u8_round(254.6), 255);
    assert_eq!(f32_to_u8_round(-1.0), 0);
    assert_eq!(f32_to_usize_round_clamped(42.4, 100), 42);
    assert_eq!(f32_to_usize_round_clamped(120.0, 100), 100);

    assert!(f64_to_f32(f64::NAN).is_nan());
    assert_eq!(f64_to_f32(f64::INFINITY), f32::INFINITY);
    assert_eq!(f64_to_f32(f64::NEG_INFINITY), f32::NEG_INFINITY);
    assert_eq!(f64_to_f32(-0.0_f64).to_bits(), (-0.0_f32).to_bits());
    assert_eq!(f64_to_f32(1e40_f64), f32::INFINITY);
    assert_eq!(f64_to_f32(-1e40_f64), f32::NEG_INFINITY);
    assert_eq!(f64_to_f32(1e-50_f64).to_bits(), 0);
    assert_eq!(f64_to_f32(-1e-50_f64).to_bits(), (-0.0_f32).to_bits());
}

#[test]
fn f64_to_f32_rounding_and_subnormal_boundaries() {
    // 1. Tie-to-even in normal range: 1.0 + 2^-24 (even mantissa -> rounds down), 1.0 + 3*2^-24 (odd -> rounds up)
    let half_ulp = f64::from_bits((1023 - 24) << 52);
    assert_eq!(f64_to_f32(1.0 + half_ulp).to_bits(), 1.0_f32.to_bits());
    assert_eq!(
        f64_to_f32(1.0 + half_ulp + f64::from_bits((1023 - 50) << 52)).to_bits(),
        f32::from_bits(1.0_f32.to_bits() + 1).to_bits()
    );
    let odd_one = f64::from(f32::from_bits(1.0_f32.to_bits() + 1));
    assert_eq!(
        f64_to_f32(odd_one + half_ulp).to_bits(),
        f32::from_bits(1.0_f32.to_bits() + 2).to_bits()
    );

    // 2. Carry into next exponent: (2.0 - 2^-24) rounds up to 2.0
    let just_below_two = f64::from(f32::from_bits(2.0_f32.to_bits() - 1)) + half_ulp;
    assert_eq!(f64_to_f32(just_below_two).to_bits(), 2.0_f32.to_bits());

    // 3. Overflow by rounding: f32::MAX + 2^103 rounds up to +Inf
    let max_plus_half = f64::from(f32::MAX) + f64::from_bits((1023 + 103) << 52);
    assert_eq!(f64_to_f32(max_plus_half), f32::INFINITY);

    // 4. Subnormal boundaries: exp64 == 873 (2^-150) tie-to-even -> 0; > 2^-150 -> 0x0000_0001
    let exp_873 = f64::from_bits(873_u64 << 52);
    assert_eq!(f64_to_f32(exp_873).to_bits(), 0);
    assert_eq!(f64_to_f32(f64::from_bits((873_u64 << 52) | 1)).to_bits(), 1);
    let subnormal_odd = f64::from(f32::from_bits(1)) + f64::from_bits(873_u64 << 52);
    assert_eq!(f64_to_f32(subnormal_odd).to_bits(), 2);

    // 5. Clamping boundary: rounded == max
    assert_eq!(f32_to_u32_round_clamped(100.0, 100), 100);
}

proptest! {
    #[test]
    fn f32_to_u32_trunc_matches_floor_on_representable_range(val in any::<f32>()) {
        let out = f32_to_u32_trunc(val);
        if val.is_nan() || val <= 0.0 {
            prop_assert_eq!(out, 0);
        } else if val >= 4_294_967_296.0 {
            prop_assert_eq!(out, u32::MAX);
        } else {
            let as_f64 = f64::from(val);
            let out_f64 = f64::from(out);
            prop_assert!(out_f64 <= as_f64);
            prop_assert!(as_f64 - out_f64 < 1.0);
        }
    }

    #[test]
    fn f32_to_u32_round_clamped_respects_bound_and_half_unit_error(
        val in any::<f32>(),
        max in any::<u32>(),
    ) {
        let out = f32_to_u32_round_clamped(val, max);
        prop_assert!(out <= max);
        if val.is_nan() || val <= 0.0 {
            prop_assert_eq!(out, 0);
        } else if val.is_finite() && val < 4_294_967_296.0 && f64::from(val) <= f64::from(max) {
            let diff = (f64::from(out) - f64::from(val)).abs();
            prop_assert!(diff <= 0.5);
        }
    }

    #[test]
    fn f32_to_u8_and_usize_match_clamped_u32(val in any::<f32>(), max_usize in 0_usize..1_000_000) {
        let u8_out = f32_to_u8_round(val);
        prop_assert_eq!(u32::from(u8_out), f32_to_u32_round_clamped(val, 255));

        let usize_out = f32_to_usize_round_clamped(val, max_usize);
        prop_assert!(usize_out <= max_usize);
        let max_u32 = u32::try_from(max_usize).unwrap_or(u32::MAX);
        prop_assert_eq!(usize_out, usize::try_from(f32_to_u32_round_clamped(val, max_u32)).unwrap_or(max_usize));
    }

    #[test]
    fn f64_to_f32_roundtrips_all_f32_values(v in any::<f32>()) {
        let converted = f64_to_f32(f64::from(v));
        if v.is_nan() {
            prop_assert!(converted.is_nan());
        } else {
            prop_assert_eq!(converted.to_bits(), v.to_bits());
        }
    }

    #[test]
    fn f64_to_f32_preserves_sign_and_monotonicity(a in any::<f64>(), b in any::<f64>()) {
        let fa = f64_to_f32(a);
        let fb = f64_to_f32(b);
        if a.is_nan() {
            prop_assert!(fa.is_nan());
        } else {
            prop_assert_eq!(fa.is_sign_negative(), a.is_sign_negative());
        }
        if !a.is_nan() && !b.is_nan() && a <= b {
            prop_assert!(fa <= fb);
        }
    }
}
