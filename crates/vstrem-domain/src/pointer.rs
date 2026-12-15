//! Pure VR/Desktop pointer stabilizer state types.

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Pointer stabilization density mode (`3dp` Desktop vs `8dp` VR Comfort).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PointerDensityMode {
    /// Standard desktop pointer hysteresis (`3.0dp`).
    #[default]
    Desktop,
    /// VR Comfort pointer hysteresis (`8.0dp`).
    Vr,
}

impl PointerDensityMode {
    /// Returns the anti-tremor hysteresis radius in density-independent pixels (`dp`).
    #[must_use]
    pub const fn hysteresis_dp(self) -> f32 {
        match self {
            Self::Desktop => 3.0,
            Self::Vr => 8.0,
        }
    }
}

/// Pure press lifecycle state for deterministic long-press (`600ms`) detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PointerPressPhase {
    /// Pointer button is not pressed.
    #[default]
    Released,
    /// Pointer button is held down for `elapsed_ms` milliseconds (`< 600ms`).
    Holding {
        /// Accumulated hold duration in milliseconds.
        elapsed_ms: u32,
    },
    /// Pointer button exceeded the `600ms` long-press threshold.
    LongPressed,
}

/// Pure state for the anti-tremor VR/Desktop pointer stabilizer.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct PointerState {
    /// Active density mode (`Desktop` `3dp` or `Vr` `8dp`).
    pub mode: PointerDensityMode,
    /// Last raw pointer position in `dp`.
    pub raw_position_dp: Vec2,
    /// Stabilized output pointer position in `dp`.
    pub stabilized_position_dp: Vec2,
    /// Current press / long-press phase.
    pub press_phase: PointerPressPhase,
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::{PointerDensityMode, PointerPressPhase, PointerState};

    #[test]
    fn density_mode_reports_expected_hysteresis_and_default_state() {
        assert!((PointerDensityMode::Desktop.hysteresis_dp() - 3.0).abs() < f32::EPSILON);
        assert!((PointerDensityMode::Vr.hysteresis_dp() - 8.0).abs() < f32::EPSILON);

        let state = PointerState::default();
        assert_eq!(state.mode, PointerDensityMode::Desktop);
        assert_eq!(state.raw_position_dp, Vec2::ZERO);
        assert_eq!(state.stabilized_position_dp, Vec2::ZERO);
        assert_eq!(state.press_phase, PointerPressPhase::Released);
    }
}
