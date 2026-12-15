//! Helper operations for [`HeadlessActor`] (log level reload, prop toggle, VRM stub).

use std::path::Path;

use glam::{Quat, Vec3};
use vstrem_domain::{
    AppEvent, AppState, AttachedProp, AvatarAssetPath, PropSlot, VrmMetadata, VrmVersion,
};
use vstrem_ipc::IpcResponse;
use vstrem_telemetry::{LogLevel, TelemetryReloadHandle};

pub fn build_auto_toggle_prop(state: &AppState, id: String) -> AppEvent {
    if let Some(existing) = state.props.props.get(&id) {
        AppEvent::ToggleProp {
            id,
            visible: !existing.visible,
        }
    } else {
        AppEvent::UpsertProp(AttachedProp {
            id,
            slot: PropSlot::Desk,
            local_offset: Vec3::ZERO,
            local_rotation: Quat::IDENTITY,
            visible: true,
        })
    }
}

pub fn apply_log_level(
    reload_handle: Option<&TelemetryReloadHandle>,
    level_str: &str,
    target: Option<&str>,
) -> IpcResponse {
    let Some(level) = parse_telemetry_level(level_str) else {
        return IpcResponse::Error {
            code: "invalid_log_level".to_owned(),
            message: format!("unsupported log level `{level_str}`"),
        };
    };
    let Some(handle) = reload_handle else {
        return IpcResponse::Ack {
            applied_events: 0,
            message: format!("log_level={level_str} (no reload handle)"),
        };
    };
    let res = target.map_or_else(
        || handle.set_default_level(level),
        |t| handle.set_target_level(t, level),
    );
    match res {
        Ok(()) => IpcResponse::Ack {
            applied_events: 0,
            message: format!("log_level={level_str}"),
        },
        Err(err) => IpcResponse::Error {
            code: "log_reload_failed".to_owned(),
            message: err.to_string(),
        },
    }
}

pub fn build_headless_vrm_stub(path: &AvatarAssetPath) -> VrmMetadata {
    let name = Path::new(path.as_str())
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("avatar");
    VrmMetadata::new(name, VrmVersion::Vrm10)
}

fn parse_telemetry_level(level: &str) -> Option<LogLevel> {
    match level {
        "trace" => Some(LogLevel::Trace),
        "debug" => Some(LogLevel::Debug),
        "info" => Some(LogLevel::Info),
        "warn" => Some(LogLevel::Warn),
        "error" => Some(LogLevel::Error),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::AvatarAssetPath;

    use super::{apply_log_level, build_headless_vrm_stub};

    #[test]
    fn validates_log_levels_and_builds_vrm_stub() -> Result<(), vstrem_domain::DomainError> {
        let ok = apply_log_level(None, "debug", None);
        assert!(matches!(ok, vstrem_ipc::IpcResponse::Ack { .. }));
        let err = apply_log_level(None, "nope", None);
        assert!(matches!(err, vstrem_ipc::IpcResponse::Error { .. }));
        let stub = build_headless_vrm_stub(&AvatarAssetPath::new("models/kuro.vrm")?);
        assert_eq!(stub.name, "kuro");
        Ok(())
    }
}
