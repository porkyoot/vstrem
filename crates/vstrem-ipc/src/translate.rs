//! Pure validation and translation from [`IpcCommand`] to deterministic `vstrem-core` actions.

use super::error::IpcError;
use super::protocol::IpcCommand;
pub use super::protocol_responses::TranslatedCommand;
use super::translate_parsers::{
    parse_aspect_ratio, parse_breathing_hz, parse_camera_slot, parse_emotion, parse_light_effect,
    parse_wink, require_finite,
};
use vstrem_domain::{
    AppEvent, AutoBlinkMode, AvatarAssetPath, FovDegrees, ScreenColorSync, UnitFloat,
    WindPhysicsState,
};

const DEFAULT_AMBIENT_INTENSITY: f32 = 0.5;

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
        other => super::translate_stage::translate_stage_and_log(other),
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
