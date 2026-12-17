//! Pure validation and translation for `vstremctl tracking` IPC commands.

use vstrem_domain::{AppEvent, TrackingProfile, UnitFloat};

use super::error::IpcError;
use super::protocol::IpcCommand;

/// Parses a biological face-tracking profile token (`lifelike`, `raw`, `cinematic`).
///
/// # Errors
///
/// Returns [`IpcError::Validation`] for unknown profile names.
pub fn parse_tracking_profile(value: &str) -> Result<TrackingProfile, IpcError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "lifelike" => Ok(TrackingProfile::Lifelike),
        "raw" => Ok(TrackingProfile::Raw),
        "cinematic" => Ok(TrackingProfile::Cinematic),
        other => Err(IpcError::Validation {
            field: "profile",
            reason: format!("unknown tracking profile `{other}`"),
        }),
    }
}

/// Translates a tracking-domain [`IpcCommand`] into `Ok(Some(event))` or `Ok(None)` for status query.
///
/// # Errors
///
/// Returns [`IpcError::Validation`] or [`IpcError::Domain`] on invalid profile or weight.
pub fn translate_tracking_event(cmd: IpcCommand) -> Result<Option<AppEvent>, IpcError> {
    match cmd {
        IpcCommand::TrackingProfile { profile } => Ok(Some(AppEvent::SetTrackingProfile(
            parse_tracking_profile(&profile)?,
        ))),
        IpcCommand::TrackingSaccades { enabled } => {
            Ok(Some(AppEvent::SetTrackingSaccades(enabled)))
        }
        IpcCommand::TrackingEyelidCoupling { weight } => {
            Ok(Some(AppEvent::SetEyelidCoupling(UnitFloat::new(weight)?)))
        }
        IpcCommand::TrackingStatus => Ok(None),
        _ => Err(IpcError::Validation {
            field: "command",
            reason: "unhandled IPC command".to_owned(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppEvent, TrackingProfile};

    use super::{parse_tracking_profile, translate_tracking_event};
    use crate::error::IpcError;
    use crate::protocol::IpcCommand;

    #[test]
    fn parses_and_translates_all_tracking_commands() -> Result<(), IpcError> {
        assert_eq!(
            parse_tracking_profile("lifelike")?,
            TrackingProfile::Lifelike
        );
        assert_eq!(parse_tracking_profile("RAW")?, TrackingProfile::Raw);
        assert_eq!(
            parse_tracking_profile("cinematic")?,
            TrackingProfile::Cinematic
        );
        assert!(parse_tracking_profile("unknown").is_err());

        assert_eq!(
            translate_tracking_event(IpcCommand::TrackingProfile {
                profile: "raw".to_owned(),
            })?,
            Some(AppEvent::SetTrackingProfile(TrackingProfile::Raw))
        );
        assert_eq!(
            translate_tracking_event(IpcCommand::TrackingSaccades { enabled: false })?,
            Some(AppEvent::SetTrackingSaccades(false))
        );
        assert!(
            translate_tracking_event(IpcCommand::TrackingEyelidCoupling { weight: 0.4 })?.is_some()
        );
        assert!(
            translate_tracking_event(IpcCommand::TrackingEyelidCoupling { weight: 2.0 }).is_err()
        );
        assert_eq!(translate_tracking_event(IpcCommand::TrackingStatus)?, None);
        Ok(())
    }
}
