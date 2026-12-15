//! Pure VR/Desktop pointer stabilizer: anti-tremor hysteresis (`8dp` VR / `3dp` Desktop) & `600ms` long-press.

use glam::Vec2;
use vstrem_domain::{PointerDensityMode, PointerPressPhase, PointerState};

const LONG_PRESS_THRESHOLD_MS: u32 = 600;

/// Switches the pointer stabilizer density mode (`Desktop` `3dp` vs `Vr` `8dp`).
pub const fn set_mode(pointer: &mut PointerState, mode: PointerDensityMode) {
    pointer.mode = mode;
}

/// Feeds a raw pointer position (`dp`) and button state through the hysteresis filter.
pub fn apply_input(pointer: &mut PointerState, position_dp: Vec2, pressed: bool) {
    if position_dp.is_finite() {
        pointer.raw_position_dp = position_dp;
        let radius = pointer.mode.hysteresis_dp();
        let delta = position_dp - pointer.stabilized_position_dp;
        let excess = (delta.length() - radius).max(0.0);
        pointer.stabilized_position_dp += delta.normalize_or_zero() * excess;
    }

    if !pressed {
        pointer.press_phase = PointerPressPhase::Released;
    } else if pointer.press_phase == PointerPressPhase::Released {
        pointer.press_phase = PointerPressPhase::Holding { elapsed_ms: 0 };
    }
}

/// Advances the deterministic long-press timer by `dt_ms` milliseconds.
pub const fn tick(pointer: &mut PointerState, dt_ms: u32) {
    if let PointerPressPhase::Holding { elapsed_ms } = pointer.press_phase {
        let next = elapsed_ms.saturating_add(dt_ms);
        if next >= LONG_PRESS_THRESHOLD_MS {
            pointer.press_phase = PointerPressPhase::LongPressed;
        } else {
            pointer.press_phase = PointerPressPhase::Holding { elapsed_ms: next };
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;
    use vstrem_domain::{PointerDensityMode, PointerPressPhase, PointerState};

    use super::{apply_input, set_mode, tick};

    #[test]
    fn hysteresis_absorbs_tremor_within_radius_and_tracks_outside() {
        let mut ptr = PointerState::default();
        apply_input(&mut ptr, Vec2::new(2.5, 0.0), false);
        assert_eq!(ptr.stabilized_position_dp, Vec2::ZERO);

        apply_input(&mut ptr, Vec2::new(5.0, 0.0), false);
        assert!((ptr.stabilized_position_dp.x - 2.0).abs() < 1e-5);

        set_mode(&mut ptr, PointerDensityMode::Vr);
        apply_input(&mut ptr, Vec2::new(9.5, 0.0), false);
        assert!((ptr.stabilized_position_dp.x - 2.0).abs() < 1e-5);

        apply_input(&mut ptr, Vec2::new(15.0, 0.0), false);
        assert!((ptr.stabilized_position_dp.x - 7.0).abs() < 1e-5);
    }

    #[test]
    fn long_press_triggers_at_600ms_and_resets_on_release() {
        let mut ptr = PointerState::default();
        apply_input(&mut ptr, Vec2::ZERO, true);
        assert_eq!(
            ptr.press_phase,
            PointerPressPhase::Holding { elapsed_ms: 0 }
        );

        tick(&mut ptr, 599);
        assert_eq!(
            ptr.press_phase,
            PointerPressPhase::Holding { elapsed_ms: 599 }
        );

        tick(&mut ptr, 1);
        assert_eq!(ptr.press_phase, PointerPressPhase::LongPressed);

        apply_input(&mut ptr, Vec2::ZERO, false);
        assert_eq!(ptr.press_phase, PointerPressPhase::Released);
    }
}
