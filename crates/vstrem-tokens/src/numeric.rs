//! Pure IEEE-754 `O(1)` bit-level numeric conversions (zero `as`, zero loops, zero `format!`).

const fn u64_low_u32(v: u64) -> u32 {
    let [b0, b1, b2, b3, ..] = v.to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

/// Truncates a non-negative `f32` to `u32` via IEEE-754 bit decomposition.
///
/// Returns `0` for `NaN` or values `<= 0.0`, and saturates to `u32::MAX` for `+Inf` or values `>= 2^32`.
#[must_use]
pub const fn f32_to_u32_trunc(val: f32) -> u32 {
    let bits = val.to_bits();
    let sign = (bits >> 31) != 0;
    let exp = (bits >> 23) & 0xFF;
    let frac = bits & 0x007F_FFFF;

    if exp == 0xFF {
        return if frac == 0 && !sign { u32::MAX } else { 0 };
    }
    if sign || exp < 127 {
        return 0;
    }
    let unbiased = exp - 127;
    if unbiased >= 32 {
        return u32::MAX;
    }
    let mantissa = 0x0080_0000 + frac;
    if unbiased >= 23 {
        mantissa << (unbiased - 23)
    } else {
        mantissa >> (23 - unbiased)
    }
}

/// Rounds a non-negative `f32` to the nearest `u32` (half away from zero) and clamps to `max`.
///
/// Returns `0` for `NaN` or values `< 0.5`, and clamps `+Inf` or values `>= 2^32` to `max`.
#[must_use]
pub const fn f32_to_u32_round_clamped(val: f32, max: u32) -> u32 {
    let rounded = f32_to_u32_round_saturated(val);
    if rounded > max { max } else { rounded }
}

const fn f32_to_u32_round_saturated(val: f32) -> u32 {
    let bits = val.to_bits();
    let sign = (bits >> 31) != 0;
    let exp = (bits >> 23) & 0xFF;
    let frac = bits & 0x007F_FFFF;

    if exp == 0xFF {
        return if frac == 0 && !sign { u32::MAX } else { 0 };
    }
    if sign || exp < 126 {
        return 0;
    }
    if exp == 126 {
        return 1;
    }
    let unbiased = exp - 127;
    if unbiased >= 32 {
        return u32::MAX;
    }
    let mantissa = 0x0080_0000 + frac;
    if unbiased >= 23 {
        return mantissa << (unbiased - 23);
    }
    let shift = 23 - unbiased;
    let int_part = mantissa >> shift;
    let half_bit = 1_u32 << (shift - 1);
    if (mantissa & half_bit) != 0 {
        int_part + 1
    } else {
        int_part
    }
}

/// Rounds a `f32` to the nearest `u8` clamped to `0..=255`.
#[must_use]
pub fn f32_to_u8_round(val: f32) -> u8 {
    u8::try_from(f32_to_u32_round_clamped(val, u32::from(u8::MAX))).unwrap_or(u8::MAX)
}

/// Rounds a `f32` to the nearest `usize` clamped to `0..=max`.
#[must_use]
pub fn f32_to_usize_round_clamped(val: f32, max: usize) -> usize {
    let max_u32 = u32::try_from(max).unwrap_or(u32::MAX);
    let rounded = f32_to_u32_round_clamped(val, max_u32);
    usize::try_from(rounded).unwrap_or(max)
}

/// Converts an IEEE-754 `f64` to `f32` with round-to-nearest-even via bit decomposition.
///
/// Properly handles `NaN` (preserving quiet `NaN`), `±Inf`, subnormals, underflow to `±0.0`, and overflow to `±Inf`.
#[must_use]
pub const fn f64_to_f32(val: f64) -> f32 {
    let bits = val.to_bits();
    let sign: u32 = if (bits >> 63) != 0 { 0x8000_0000 } else { 0 };
    let exp64 = u64_low_u32((bits >> 52) & 0x7FF);
    let frac64 = bits & 0x000F_FFFF_FFFF_FFFF;

    if exp64 == 0x7FF {
        return f64_special_to_f32(sign, frac64);
    }
    if exp64 < 873 {
        return f32::from_bits(sign);
    }
    if exp64 >= 1151 {
        return f32::from_bits(sign + 0x7F80_0000);
    }
    let sig64 = 0x0010_0000_0000_0000 + frac64;
    if exp64 <= 896 {
        f64_subnormal_to_f32(sign, exp64, sig64)
    } else {
        f64_normal_to_f32(sign, exp64, sig64)
    }
}

const fn f64_special_to_f32(sign: u32, frac64: u64) -> f32 {
    if frac64 == 0 {
        f32::from_bits(sign + 0x7F80_0000)
    } else {
        f32::from_bits(sign + 0x7FC0_0000)
    }
}

const fn f64_subnormal_to_f32(sign: u32, exp64: u32, sig64: u64) -> f32 {
    let shift = 926 - exp64;
    let mant = u64_low_u32(sig64 >> shift);
    let half = 1_u64 << (shift - 1);
    let rem = sig64 & ((1_u64 << shift) - 1);
    let round_up = rem > half || (rem == half && (mant & 1) != 0);
    let rounded = if round_up { mant + 1 } else { mant };
    f32::from_bits(sign + rounded)
}

const fn f64_normal_to_f32(sign: u32, exp64: u32, sig64: u64) -> f32 {
    let exp32 = exp64 - 896;
    let mant = u64_low_u32(sig64 >> 29) & 0x007F_FFFF;
    let half = 1_u64 << 28;
    let rem = sig64 & ((1_u64 << 29) - 1);
    let round_up = rem > half || (rem == half && (mant & 1) != 0);
    let (final_exp, final_mant) = if round_up {
        let next = mant + 1;
        if next == 0x0080_0000 {
            (exp32 + 1, 0)
        } else {
            (exp32, next)
        }
    } else {
        (exp32, mant)
    };
    if final_exp >= 255 {
        f32::from_bits(sign + 0x7F80_0000)
    } else {
        f32::from_bits(sign + (final_exp << 23) + final_mant)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        f32_to_u8_round, f32_to_u32_round_clamped, f32_to_u32_trunc, f32_to_usize_round_clamped,
        f64_to_f32,
    };

    #[test]
    fn numeric_conversions_cover_basic_and_edge_cases() {
        assert_eq!(f32_to_u32_trunc(12.9), 12);
        assert_eq!(f32_to_u32_trunc(-1.0), 0);
        assert_eq!(f32_to_u32_round_clamped(65_600.4, 100_000), 65_600);
        assert_eq!(f32_to_u8_round(127.6), 128);
        assert_eq!(f32_to_usize_round_clamped(15.2, 10), 10);
        assert_eq!(f64_to_f32(1.5_f64).to_bits(), 1.5_f32.to_bits());
    }
}
