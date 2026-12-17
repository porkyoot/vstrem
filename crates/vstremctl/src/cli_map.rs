//! Pure conversion from parsed `vstremctl` CLI commands into typed [`IpcCommand`]s.

use vstrem_ipc::IpcCommand;

use super::cli::{
    AvatarCommand, CameraCommand, ExpressionCommand, FxCommand, LightCommand, LogCommand,
    MotionCommand, PropCommand, RootCommand,
};
use super::cli_tracking::TrackingCommand;

/// Converts a one-shot CLI [`RootCommand`] into an [`IpcCommand`], returning `None` for `Tui`/`Mcp`.
///
/// # Errors
///
/// Returns an error string when an `on`/`off` toggle argument is invalid.
pub fn to_ipc_command(cmd: RootCommand) -> Result<Option<IpcCommand>, String> {
    match cmd {
        RootCommand::Tui | RootCommand::Mcp => Ok(None),
        RootCommand::Status { .. } => Ok(Some(IpcCommand::GetStatus)),
        RootCommand::Avatar {
            action: AvatarCommand::Load { path },
        } => Ok(Some(IpcCommand::AvatarLoad { path })),
        RootCommand::Camera { action } => Ok(Some(map_camera(action))),
        RootCommand::Expression { action } => map_expression(action).map(Some),
        RootCommand::Motion { action } => Ok(Some(map_motion(action))),
        RootCommand::Tracking { action } => map_tracking(action).map(Some),
        RootCommand::Wind {
            on,
            angle,
            force,
            gust,
        } => Ok(Some(IpcCommand::WindSet {
            enabled: on,
            angle_deg: angle,
            force,
            gust,
        })),
        other => map_stage_and_ops(other),
    }
}

fn map_camera(action: CameraCommand) -> IpcCommand {
    match action {
        CameraCommand::Preset { slot } => IpcCommand::CameraPreset { slot },
        CameraCommand::Save { slot } => IpcCommand::CameraSave { slot },
        CameraCommand::Orbit { yaw, pitch, dist } => IpcCommand::CameraOrbit {
            yaw_deg: yaw,
            pitch_deg: pitch,
            dist_delta_m: dist,
        },
        CameraCommand::Fov { degrees } => IpcCommand::CameraFov { degrees },
        CameraCommand::Aspect { preset } => IpcCommand::CameraAspect { preset },
    }
}

fn map_expression(action: ExpressionCommand) -> Result<IpcCommand, String> {
    match action {
        ExpressionCommand::Set { preset, weight } => {
            Ok(IpcCommand::ExpressionSet { preset, weight })
        }
        ExpressionCommand::Wink { side } => Ok(IpcCommand::ExpressionWink { side }),
        ExpressionCommand::Blink { state } => Ok(IpcCommand::ExpressionBlink {
            enabled: parse_on_off(&state)?,
        }),
    }
}

const fn map_motion(action: MotionCommand) -> IpcCommand {
    match action {
        MotionCommand::Breathing { bpm, amp } => IpcCommand::MotionBreathing {
            bpm,
            amplitude: amp,
        },
        MotionCommand::Recalibrate => IpcCommand::MotionRecalibrate,
    }
}

fn map_tracking(action: TrackingCommand) -> Result<IpcCommand, String> {
    match action {
        TrackingCommand::Profile { profile } => Ok(IpcCommand::TrackingProfile { profile }),
        TrackingCommand::Saccades { state } => Ok(IpcCommand::TrackingSaccades {
            enabled: parse_on_off(&state)?,
        }),
        TrackingCommand::EyelidCoupling { weight } => {
            Ok(IpcCommand::TrackingEyelidCoupling { weight })
        }
        TrackingCommand::Status { .. } => Ok(IpcCommand::TrackingStatus),
    }
}

fn map_stage_and_ops(cmd: RootCommand) -> Result<Option<IpcCommand>, String> {
    match cmd {
        RootCommand::Light { action } => match action {
            LightCommand::Ambient { state, intensity } => Ok(Some(IpcCommand::LightAmbient {
                enabled: parse_on_off(&state)?,
                intensity,
            })),
            LightCommand::Effect { kind } => Ok(Some(IpcCommand::LightEffect { kind })),
        },
        RootCommand::Prop {
            action: PropCommand::Toggle { id, visible },
        } => Ok(Some(IpcCommand::PropToggle { id, visible })),
        RootCommand::Fx { action } => match action {
            FxCommand::Spawn { kind, ms } => Ok(Some(IpcCommand::FxSpawn { kind, ttl_ms: ms })),
            FxCommand::Clear => Ok(Some(IpcCommand::FxClear)),
        },
        RootCommand::Rig { mode } => Ok(Some(IpcCommand::RigMode { mode })),
        RootCommand::Log {
            action: LogCommand::Level { level, target },
        } => Ok(Some(IpcCommand::LogLevel { level, target })),
        _ => Ok(None),
    }
}

fn parse_on_off(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "1" => Ok(true),
        "off" | "false" | "0" => Ok(false),
        other => Err(format!("expected `on` or `off`, got `{other}`")),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_on_off, to_ipc_command};
    use crate::cli::RootCommand;

    #[test]
    fn maps_on_off_and_ignores_tui_mcp_modes() -> Result<(), String> {
        assert!(parse_on_off("on")?);
        assert!(!parse_on_off("off")?);
        assert!(parse_on_off("maybe").is_err());
        assert_eq!(to_ipc_command(RootCommand::Tui)?, None);
        assert_eq!(to_ipc_command(RootCommand::Mcp)?, None);
        Ok(())
    }
}
