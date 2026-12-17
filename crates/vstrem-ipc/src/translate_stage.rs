//! Translation helpers for Stage FX, Props, `LogLevel`, and Safe-Stream Staging IPC commands.

use vstrem_domain::AppEvent;
use vstrem_tokens::TelemetryTokens;

use super::error::IpcError;
use super::protocol::IpcCommand;
use super::protocol_responses::TranslatedCommand;
use super::translate_parsers::{parse_fx_kind, parse_log_level, parse_rig_mode, require_non_empty};

const DEFAULT_FX_TTL_MS: u32 = 3_000;

pub fn translate_stage_and_log(cmd: IpcCommand) -> Result<TranslatedCommand, IpcError> {
    match cmd {
        IpcCommand::PropToggle { id, visible } => translate_prop_toggle(&id, visible),
        IpcCommand::FxSpawn { kind, ttl_ms } => translate_fx_spawn(&kind, ttl_ms),
        IpcCommand::FxClear => Ok(TranslatedCommand::Events(vec![AppEvent::ClearStageFx])),
        IpcCommand::RigMode { mode } => Ok(TranslatedCommand::Events(vec![
            AppEvent::SetPeripheralMode(parse_rig_mode(&mode)?),
        ])),
        IpcCommand::LogLevel { level, target } => translate_log_level(&level, target.as_deref()),
        IpcCommand::StageCommit => Ok(TranslatedCommand::StageCommit),
        IpcCommand::StageDiscard => Ok(TranslatedCommand::StageDiscard),
        IpcCommand::StudioNavigate { route } => Ok(TranslatedCommand::StudioNavigate(route)),
        IpcCommand::GetTelemetryFeed { since_seq } => {
            Ok(TranslatedCommand::GetTelemetryFeed { since_seq })
        }
        other => Ok(super::translate_tracking::translate_tracking_event(other)?
            .map_or(TranslatedCommand::QueryStatus, |ev| {
                TranslatedCommand::Events(vec![ev])
            })),
    }
}

fn translate_prop_toggle(id: &str, visible: Option<bool>) -> Result<TranslatedCommand, IpcError> {
    let clean_id = require_non_empty("id", id)?;
    match visible {
        Some(vis) => Ok(TranslatedCommand::Events(vec![AppEvent::ToggleProp {
            id: clean_id,
            visible: vis,
        }])),
        None => Ok(TranslatedCommand::TogglePropAuto { id: clean_id }),
    }
}

fn translate_fx_spawn(kind: &str, ttl_ms: Option<u32>) -> Result<TranslatedCommand, IpcError> {
    let fx_kind = parse_fx_kind(kind)?;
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

fn translate_log_level(level: &str, target: Option<&str>) -> Result<TranslatedCommand, IpcError> {
    let clean_level = parse_log_level(level)?;
    let clean_target = target.map(|t| require_non_empty("target", t)).transpose()?;
    Ok(TranslatedCommand::SetLogLevel {
        level: clean_level,
        target: clean_target,
    })
}

#[cfg(test)]
mod tests {
    use vstrem_domain::StudioRoute;

    use super::translate_stage_and_log;
    use crate::error::IpcError;
    use crate::protocol::IpcCommand;
    use crate::protocol_responses::TranslatedCommand;

    #[test]
    fn translates_staging_and_feed_commands() -> Result<(), IpcError> {
        assert_eq!(
            translate_stage_and_log(IpcCommand::StageCommit)?,
            TranslatedCommand::StageCommit
        );
        assert_eq!(
            translate_stage_and_log(IpcCommand::StageDiscard)?,
            TranslatedCommand::StageDiscard
        );
        assert_eq!(
            translate_stage_and_log(IpcCommand::StudioNavigate {
                route: StudioRoute::SystemTelemetryTui
            })?,
            TranslatedCommand::StudioNavigate(StudioRoute::SystemTelemetryTui)
        );
        assert_eq!(
            translate_stage_and_log(IpcCommand::GetTelemetryFeed { since_seq: 42 })?,
            TranslatedCommand::GetTelemetryFeed { since_seq: 42 }
        );
        Ok(())
    }
}
