//! Emotion presets, auto-blink, wink overrides, and facial expression state.

use serde::{Deserialize, Serialize};

use super::arkit_array::{BlendshapeArray, MorphMask};
use super::primitives::UnitFloat;

/// High-level VRM facial emotion preset.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
pub enum EmotionPreset {
    /// Resting neutral expression.
    #[default]
    Neutral,
    /// Joyful / smiling expression.
    Happy,
    /// Angry / furrowed expression.
    Angry,
    /// Sad / melancholic expression.
    Sad,
    /// Calm / relaxed expression.
    Relaxed,
    /// Surprised / wide-eyed expression.
    Surprised,
}

/// Deterministic auto-blink scheduler mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AutoBlinkMode {
    /// Automatic blinking is disabled.
    Disabled,
    /// Automatic blinking is active using the deterministic PRNG cadence.
    #[default]
    Enabled,
}

/// Active manual wink override state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum WinkState {
    /// No wink override active.
    #[default]
    None,
    /// Left eye wink override active.
    Left,
    /// Right eye wink override active.
    Right,
}

/// Pure facial expression, 52-blendshape, auto-blink, and wink state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExpressionState {
    /// Tracked `ARKit` blendshape weights in `[0.0, 1.0]` (mutated only by observation inputs).
    pub tracked_blendshapes: BlendshapeArray,
    /// Bitmask of `ARKit` blendshapes supported by the active VRM avatar.
    pub available_morph_mask: MorphMask,
    /// Active VRM emotion preset.
    pub emotion: EmotionPreset,
    /// Target emotion blend weight in `[0.0, 1.0]`.
    pub emotion_weight: UnitFloat,
    /// Damped current emotion blend weight converging toward `emotion_weight`.
    pub current_emotion_weight: UnitFloat,
    /// Whether deterministic auto-blink is enabled.
    pub auto_blink: AutoBlinkMode,
    /// Countdown timer in seconds until the next automatic blink.
    pub blink_timer_s: f32,
    /// Active blink pulse elapsed time in seconds (`0.0` when eyes are open).
    pub blink_phase_s: f32,
    /// Remaining seconds during which OSC eye tracking suppresses auto-blink.
    pub osc_eye_override_s: f32,
    /// Timeout in milliseconds before procedural auto-blink resumes after live OSC silence.
    pub tracking_timeout_ms: u32,
    /// Active manual left/right wink override.
    pub wink: WinkState,
}

impl Default for ExpressionState {
    fn default() -> Self {
        Self {
            tracked_blendshapes: BlendshapeArray::ZERO,
            available_morph_mask: MorphMask::ALL,
            emotion: EmotionPreset::Neutral,
            emotion_weight: UnitFloat::ZERO,
            current_emotion_weight: UnitFloat::ZERO,
            auto_blink: AutoBlinkMode::Enabled,
            blink_timer_s: 3.0,
            blink_phase_s: 0.0,
            osc_eye_override_s: 0.0,
            tracking_timeout_ms: 1_000,
            wink: WinkState::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{AutoBlinkMode, EmotionPreset, ExpressionState, WinkState};
    use crate::arkit::ArkitBlendshape;

    #[test]
    fn arkit_catalog_contains_52_distinct_shapes() {
        let unique: BTreeSet<ArkitBlendshape> = ArkitBlendshape::ALL.into_iter().collect();
        assert_eq!(unique.len(), 52);

        let state = ExpressionState::default();
        assert_eq!(state.emotion, EmotionPreset::Neutral);
        assert_eq!(state.auto_blink, AutoBlinkMode::Enabled);
        assert_eq!(state.wink, WinkState::None);
        assert!((state.blink_timer_s - 3.0).abs() < f32::EPSILON);
    }
}
