//! Pure validation and translation from [`IpcCommand`] to deterministic `vstrem-core` actions.

use vstrem_domain::{
    AppEvent, AutoBlinkMode, AvatarAssetPath, FovDegrees, ScreenColorSync, UnitFloat,
    WindPhysicsState,
};
use vstrem_tokens::TelemetryTokens;

use super::error::IpcError;
use super::protocol::IpcCommand;
use super::translate_parsers::{
    parse_aspect_ratio, parse_breathing_hz, parse_camera_slot, parse_emotion, parse_fx_kind,
    parse_light_effect, parse_log_level, parse_rig_mode, parse_wink, require_finite,
    require_non_empty,
};

const DEFAULT_AMBIENT_INTENSITY: f32 = 0.5;
const DEFAULT_FX_TTL_MS: u32 = 3_000;

/// Validated runtime action produced from an [`IpcCommand`].
#[derive(Debug, Clone, PartialEq)]
pub enum TranslatedCommand {
    /// Query current `AppState` and `RuntimeMetrics` without mutating state.
    QueryStatus,
    /// Apply one or more pure [`AppEvent`]s sequentially through `vstrem_core::reduce`.
    Events(Vec<AppEvent>),
    /// Flip visibility of prop `id` (or attach it visibly if absent).
    TogglePropAuto {
        /// Validated non-empty prop identifier.
        id: String,
    },
    /// Dynamically reload the `tracing` / `tui-logger` verbosity filter.
    SetLogLevel {
        /// Validated canonical level keyword (`trace`..`error`).
        level: &'static str,
        /// Optional validated crate/module target.
        target: Option<String>,
    },
}

/// Validates and translates an [`IpcCommand`] into a [`TranslatedCommand`].
///
/// # Errors
///
/// Returns [`IpcError::Validation`] or [`IpcError::Domain`] when any field violates
/// range, finiteness, or domain invariants.
pub fn translate_command(cmd: IpcCommand) -> Result<TranslatedCommand, IpcError> {
    match cmd {
        IpcCommand::GetStatus => Ok(TranslatedCommand::QueryStatus),
        IpcCommand::AvatarLoad { path } => Ok(TranslatedCommand::Events(vec![
            AppEvent::LoadAvatarRequested(AvatarAssetPath::new(path)?),
        ])),
        IpcCommand::CameraPreset { slot } => Ok(TranslatedCommand::Events(vec![
            AppEvent::SelectCameraPreset(parse_camera_slot(slot)?),
        ])),
        IpcCommand::CameraSave { slot } => {
            Ok(TranslatedCommand::Events(vec![AppEvent::SaveCameraPreset(
                parse_camera_slot(slot)?,
            )]))
        }
        IpcCommand::CameraOrbit {
            yaw_deg,
            pitch_deg,
            dist_delta_m,
        } => translate_orbit(yaw_deg, pitch_deg, dist_delta_m),
        IpcCommand::CameraFov { degrees } => {
            Ok(TranslatedCommand::Events(vec![AppEvent::CameraSetFov(
                FovDegrees::new(degrees)?,
            )]))
        }
        IpcCommand::CameraAspect { preset } => {
            Ok(TranslatedCommand::Events(vec![AppEvent::SetAspectRatio(
                parse_aspect_ratio(&preset)?,
            )]))
        }
        other => translate_avatar_and_stage(other),
    }
}

fn translate_orbit(
    yaw_deg: f32,
    pitch_deg: f32,
    dist_delta_m: f32,
) -> Result<TranslatedCommand, IpcError> {
    let yaw = require_finite("yaw_deg", yaw_deg)?.to_radians();
    let pitch = require_finite("pitch_deg", pitch_deg)?.to_radians();
    let dist = require_finite("dist_delta_m", dist_delta_m)?;
    let mut events = vec![AppEvent::CameraOrbit {
        delta_yaw: yaw,
        delta_pitch: pitch,
    }];
    if dist != 0.0 {
        events.push(AppEvent::CameraZoom(dist));
    }
    Ok(TranslatedCommand::Events(events))
}

fn translate_avatar_and_stage(cmd: IpcCommand) -> Result<TranslatedCommand, IpcError> {
    match cmd {
        IpcCommand::ExpressionSet { preset, weight } => {
            let emotion = parse_emotion(&preset)?;
            let unit = UnitFloat::new(weight.unwrap_or(1.0))?;
            Ok(TranslatedCommand::Events(vec![AppEvent::SetEmotion {
                preset: emotion,
                weight: unit,
            }]))
        }
        IpcCommand::ExpressionWink { side } => {
            Ok(TranslatedCommand::Events(vec![AppEvent::SetWink(
                parse_wink(&side)?,
            )]))
        }
        IpcCommand::ExpressionBlink { enabled } => {
            let mode = if enabled {
                AutoBlinkMode::Enabled
            } else {
                AutoBlinkMode::Disabled
            };
            Ok(TranslatedCommand::Events(vec![AppEvent::SetAutoBlink(
                mode,
            )]))
        }
        IpcCommand::MotionBreathing { bpm, amplitude } => {
            Ok(TranslatedCommand::Events(vec![AppEvent::SetBreathing {
                rate_hz: parse_breathing_hz(bpm)?,
                amplitude: UnitFloat::new(amplitude)?,
            }]))
        }
        IpcCommand::MotionRecalibrate => {
            Ok(TranslatedCommand::Events(vec![AppEvent::RecalibratePose]))
        }
        other => translate_environment_and_ops(other),
    }
}

fn translate_environment_and_ops(cmd: IpcCommand) -> Result<TranslatedCommand, IpcError> {
    match cmd {
        IpcCommand::WindSet {
            enabled,
            angle_deg,
            force,
            gust,
        } => {
            let angle = require_finite("angle_deg", angle_deg)?.to_radians();
            let speed = UnitFloat::new(force)?;
            let gust_strength = UnitFloat::new(gust)?;
            let wind = WindPhysicsState {
                enabled,
                direction_rad: angle,
                speed,
                gust_strength,
                ..WindPhysicsState::default()
            };
            Ok(TranslatedCommand::Events(vec![AppEvent::SetWind(wind)]))
        }
        IpcCommand::LightAmbient { enabled, intensity } => {
            let sync = if enabled {
                ScreenColorSync::Active {
                    blend: UnitFloat::new(intensity.unwrap_or(DEFAULT_AMBIENT_INTENSITY))?,
                }
            } else {
                ScreenColorSync::Off
            };
            Ok(TranslatedCommand::Events(vec![
                AppEvent::SetScreenColorSync(sync),
            ]))
        }
        IpcCommand::LightEffect { kind } => {
            Ok(TranslatedCommand::Events(vec![AppEvent::TriggerFlash(
                parse_light_effect(&kind)?,
            )]))
        }
        other => translate_stage_and_log(other),
    }
}

fn translate_stage_and_log(cmd: IpcCommand) -> Result<TranslatedCommand, IpcError> {
    match cmd {
        IpcCommand::PropToggle { id, visible } => {
            let clean_id = require_non_empty("id", &id)?;
            match visible {
                Some(vis) => Ok(TranslatedCommand::Events(vec![AppEvent::ToggleProp {
                    id: clean_id,
                    visible: vis,
                }])),
                None => Ok(TranslatedCommand::TogglePropAuto { id: clean_id }),
            }
        }
        IpcCommand::FxSpawn { kind, ttl_ms } => {
            let fx_kind = parse_fx_kind(&kind)?;
            let ttl = ttl_ms.unwrap_or(DEFAULT_FX_TTL_MS);
            if ttl == 0 {
                return Err(IpcError::Validation {
                    field: "ttl_ms",
                    reason: "ttl_ms must be > 0".to_owned(),
                });
            }
            let tint = TelemetryTokens::solarized_dark().warn;
            Ok(TranslatedCommand::Events(vec![AppEvent::SpawnStageFx {
                kind: fx_kind,
                tint,
                ttl_ms: ttl,
            }]))
        }
        IpcCommand::FxClear => Ok(TranslatedCommand::Events(vec![AppEvent::ClearStageFx])),
        IpcCommand::RigMode { mode } => Ok(TranslatedCommand::Events(vec![
            AppEvent::SetPeripheralMode(parse_rig_mode(&mode)?),
        ])),
        IpcCommand::LogLevel { level, target } => {
            let clean_level = parse_log_level(&level)?;
            let clean_target = target
                .as_deref()
                .map(|t| require_non_empty("target", t))
                .transpose()?;
            Ok(TranslatedCommand::SetLogLevel {
                level: clean_level,
                target: clean_target,
            })
        }
        other => Ok(super::translate_tracking::translate_tracking_event(other)?
            .map_or(TranslatedCommand::QueryStatus, |ev| {
                TranslatedCommand::Events(vec![ev])
            })),
    }
}

#[cfg(test)]
mod tests {
    use super::{TranslatedCommand, translate_command};
    use crate::error::IpcError;
    use crate::protocol::IpcCommand;

    #[test]
    fn translates_status_and_recalibrate_commands() -> Result<(), IpcError> {
        assert_eq!(
            translate_command(IpcCommand::GetStatus)?,
            TranslatedCommand::QueryStatus
        );
        assert!(matches!(
            translate_command(IpcCommand::MotionRecalibrate)?,
            TranslatedCommand::Events(ev) if ev.len() == 1
        ));
        Ok(())
    }
}
