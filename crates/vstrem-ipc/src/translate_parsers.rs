//! Pure parsers and range validators for `vstrem-ipc` command arguments.

use vstrem_domain::{
    AspectRatioPreset, CameraPresetSlot, EmotionPreset, PeripheralMode, StageFxKind, TimedFlash,
    UnitFloat, WinkState,
};
use vstrem_tokens::TelemetryTokens;

use super::error::IpcError;

/// Parses a one-based camera preset slot (`1..=8`) into [`CameraPresetSlot`].
///
/// # Errors
///
/// Returns [`IpcError::Validation`] if `slot` is outside `1..=8`.
pub fn parse_camera_slot(slot: u8) -> Result<CameraPresetSlot, IpcError> {
    CameraPresetSlot::ALL
        .get(usize::from(slot.wrapping_sub(1)))
        .copied()
        .ok_or_else(|| IpcError::Validation {
            field: "slot",
            reason: format!("expected 1..=8, got {slot}"),
        })
}

/// Parses a framing aspect ratio string (`21:9`, `16:9`, `9:16`, `1:1`, `4:3`).
///
/// # Errors
///
/// Returns [`IpcError::Validation`] for unsupported ratio strings.
pub fn parse_aspect_ratio(value: &str) -> Result<AspectRatioPreset, IpcError> {
    match value.trim() {
        "21:9" => Ok(AspectRatioPreset::Ultrawide21x9),
        "16:9" => Ok(AspectRatioPreset::Widescreen16x9),
        "9:16" => Ok(AspectRatioPreset::Vertical9x16),
        "1:1" => Ok(AspectRatioPreset::Square1x1),
        "4:3" => Ok(AspectRatioPreset::Classic4x3),
        other => Err(IpcError::Validation {
            field: "aspect",
            reason: format!("unsupported aspect ratio `{other}`"),
        }),
    }
}

const EMOTION_ALIASES: &[(&str, EmotionPreset)] = &[
    ("neutral", EmotionPreset::Neutral),
    ("happy", EmotionPreset::Happy),
    ("joy", EmotionPreset::Happy),
    ("angry", EmotionPreset::Angry),
    ("sad", EmotionPreset::Sad),
    ("sorrow", EmotionPreset::Sad),
    ("relaxed", EmotionPreset::Relaxed),
    ("fun", EmotionPreset::Relaxed),
    ("surprised", EmotionPreset::Surprised),
];

/// Parses a VRM emotion preset name or VRM 0.x alias (case-insensitive).
///
/// # Errors
///
/// Returns [`IpcError::Validation`] for unknown emotion names.
pub fn parse_emotion(value: &str) -> Result<EmotionPreset, IpcError> {
    let normalized = value.trim().to_ascii_lowercase();
    EMOTION_ALIASES
        .iter()
        .find_map(|&(alias, preset)| (alias == normalized).then_some(preset))
        .ok_or_else(|| IpcError::Validation {
            field: "preset",
            reason: format!("unknown emotion preset `{normalized}`"),
        })
}

/// Parses a wink side token (`left`, `right`, `none`).
///
/// # Errors
///
/// Returns [`IpcError::Validation`] for unknown wink sides.
pub fn parse_wink(value: &str) -> Result<WinkState, IpcError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "left" => Ok(WinkState::Left),
        "right" => Ok(WinkState::Right),
        "none" | "off" => Ok(WinkState::None),
        other => Err(IpcError::Validation {
            field: "side",
            reason: format!("unsupported wink side `{other}`"),
        }),
    }
}

/// Parses a Stage FX kind token (`confetti`, `hearts`, `sparkles`, `spotlight`, `prop`).
///
/// # Errors
///
/// Returns [`IpcError::Validation`] for unknown FX kinds.
pub fn parse_fx_kind(value: &str) -> Result<StageFxKind, IpcError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "confetti" => Ok(StageFxKind::Confetti),
        "hearts" | "emote" => Ok(StageFxKind::FloatingEmote),
        "sparkles" => Ok(StageFxKind::Sparkles),
        "spotlight" => Ok(StageFxKind::SpotlightSweep),
        "prop" => Ok(StageFxKind::AnimatedProp),
        other => Err(IpcError::Validation {
            field: "kind",
            reason: format!("unknown stage FX kind `{other}`"),
        }),
    }
}

/// Parses a peripheral rig mode (`auto`, `gamepad`, `kbm`, `none`).
///
/// # Errors
///
/// Returns [`IpcError::Validation`] for unknown rig mode names.
pub fn parse_rig_mode(value: &str) -> Result<Option<PeripheralMode>, IpcError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "auto" => Ok(None),
        "gamepad" => Ok(Some(PeripheralMode::Gamepad)),
        "kbm" => Ok(Some(PeripheralMode::KeyboardMouse)),
        "none" => Ok(Some(PeripheralMode::HandsFree)),
        other => Err(IpcError::Validation {
            field: "mode",
            reason: format!("unknown rig mode `{other}`"),
        }),
    }
}

/// Parses a `tracing` log verbosity keyword (`trace`, `debug`, `info`, `warn`, `error`).
///
/// # Errors
///
/// Returns [`IpcError::Validation`] for unsupported log levels.
pub fn parse_log_level(value: &str) -> Result<&'static str, IpcError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "trace" => Ok("trace"),
        "debug" => Ok("debug"),
        "info" => Ok("info"),
        "warn" => Ok("warn"),
        "error" => Ok("error"),
        other => Err(IpcError::Validation {
            field: "level",
            reason: format!("unsupported log level `{other}`"),
        }),
    }
}

/// Builds a token-derived CIELAB [`TimedFlash`] for a lighting effect (`flash` or `neon`).
///
/// # Errors
///
/// Returns [`IpcError::Validation`] for unknown lighting effect kinds.
pub fn parse_light_effect(kind: &str) -> Result<TimedFlash, IpcError> {
    let tokens = TelemetryTokens::solarized_dark();
    match kind.trim().to_ascii_lowercase().as_str() {
        "flash" => Ok(TimedFlash {
            color: tokens.foreground,
            intensity: UnitFloat::ONE,
            remaining_ms: 450,
            duration_ms: 450,
        }),
        "neon" => Ok(TimedFlash {
            color: tokens.info,
            intensity: UnitFloat::clamped(0.85),
            remaining_ms: 1200,
            duration_ms: 1200,
        }),
        other => Err(IpcError::Validation {
            field: "effect",
            reason: format!("unknown lighting effect `{other}`"),
        }),
    }
}

/// Validates breathing BPM (`3..=120`) and converts it to Hz.
///
/// # Errors
///
/// Returns [`IpcError::Validation`] if `bpm` is non-finite or outside `3.0..=120.0`.
pub fn parse_breathing_hz(bpm: f32) -> Result<f32, IpcError> {
    let ok = require_finite("bpm", bpm)?;
    if !(3.0..=120.0).contains(&ok) {
        return Err(IpcError::Validation {
            field: "bpm",
            reason: format!("expected 3.0..=120.0, got {ok}"),
        });
    }
    Ok(ok / 60.0)
}

/// Validates that `value` is finite.
///
/// # Errors
///
/// Returns [`IpcError::Validation`] if `value` is `NaN` or infinite.
pub fn require_finite(field: &'static str, value: f32) -> Result<f32, IpcError> {
    if !value.is_finite() {
        return Err(IpcError::Validation {
            field,
            reason: "value must be finite".to_owned(),
        });
    }
    Ok(value)
}

/// Validates that `value` is non-empty after trimming.
///
/// # Errors
///
/// Returns [`IpcError::Validation`] if `value` is blank.
pub fn require_non_empty(field: &'static str, value: &str) -> Result<String, IpcError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(IpcError::Validation {
            field,
            reason: "value must not be empty".to_owned(),
        });
    }
    Ok(trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{parse_camera_slot, parse_log_level, require_finite, require_non_empty};
    use crate::error::IpcError;

    #[test]
    fn validates_slots_levels_finiteness_and_non_empty() -> Result<(), IpcError> {
        assert_eq!(parse_camera_slot(1)?.index(), 0);
        assert!(parse_camera_slot(0).is_err());
        assert_eq!(parse_log_level("DEBUG")?, "debug");
        assert!((require_finite("x", 1.5)? - 1.5).abs() < f32::EPSILON);
        assert!(require_finite("x", f32::NAN).is_err());
        assert_eq!(require_non_empty("id", " hat ")?, "hat");
        assert!(require_non_empty("id", "   ").is_err());
        Ok(())
    }
}
