//! Pure deterministic `SplitMix64` PRNG state (zero OS randomness).

use serde::{Deserialize, Serialize};

/// Deterministic pure `SplitMix64` PRNG state (zero OS randomness).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RngState {
    state: u64,
}

impl RngState {
    /// Creates a new deterministic PRNG initialized with `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Advances the `SplitMix64` state and returns the next pseudo-random `u64`.
    #[must_use]
    pub const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Advances the PRNG and returns a deterministic float in `[0.0, 1.0]`.
    #[must_use]
    pub fn next_unit_f32(&mut self) -> f32 {
        let top16 = u16::try_from(self.next_u64() >> 48).unwrap_or(0);
        f32::from(top16) / f32::from(u16::MAX)
    }
}

impl Default for RngState {
    fn default() -> Self {
        Self::new(0x5653_5452_454D_0001)
    }
}

#[cfg(test)]
mod tests {
    use super::RngState;

    #[test]
    fn splitmix64_sequence_is_deterministic_and_non_constant() {
        let mut a = RngState::new(42);
        let mut b = RngState::new(42);
        let v1 = a.next_u64();
        let v2 = a.next_u64();
        assert_eq!(v1, b.next_u64());
        assert_eq!(v2, b.next_u64());
        assert_ne!(v1, v2);
        assert_eq!(v1, 0xBDD7_3226_2FEB_6E95);

        let mut u = RngState::default();
        let f1 = u.next_unit_f32();
        let f2 = u.next_unit_f32();
        assert!((0.0..=1.0).contains(&f1));
        assert!((0.0..=1.0).contains(&f2));
        assert!((f1 - f2).abs() > 1e-4);
    }
}
