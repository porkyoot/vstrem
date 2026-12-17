//! Pure formatting helpers for `vstremctl` CLI responses (`--json` and human-readable).

use vstrem_ipc::IpcResponse;
use vstrem_telemetry::{SnapshotMetrics, TelemetrySnapshot};

/// Formats an [`IpcResponse`] as either pretty JSON or concise terminal text.
///
/// # Errors
///
/// Returns an error string if JSON serialization fails.
pub fn format_response(response: &IpcResponse, as_json: bool) -> Result<String, String> {
    if as_json {
        return serde_json::to_string_pretty(response).map_err(|err| err.to_string());
    }
    Ok(match response {
        IpcResponse::Ack {
            applied_events,
            message,
        } => format!("ok ({applied_events} events): {message}"),
        IpcResponse::Status { state, metrics } => format_status(state, *metrics),
        IpcResponse::TelemetryFeed {
            metrics,
            entries,
            latest_seq,
            ..
        } => format!(
            "telemetry_feed fps={:.1} entries={} latest_seq={latest_seq}",
            metrics.fps,
            entries.len()
        ),
        IpcResponse::Error { code, message } => format!("error [{code}]: {message}"),
    })
}

fn format_status(state: &vstrem_domain::AppState, metrics: vstrem_ipc::RuntimeMetrics) -> String {
    let snap = TelemetrySnapshot::from_app_state(
        state,
        SnapshotMetrics {
            fps: metrics.fps,
            frame_time_ms: metrics.frame_time_ms,
            pipewire_active: metrics.pipewire_active,
            ipc_commands_total: metrics.ipc_commands_total,
        },
    );
    let pw = if snap.pipewire_active {
        "active"
    } else {
        "idle"
    };
    format!(
        "avatar={} fps={:.1} ({:.2}ms) osc={} pipewire={pw} cam={}({}) expr={} wind={} fx={} ipc={}",
        snap.avatar_label,
        snap.fps,
        snap.frame_time_ms,
        snap.osc_label,
        snap.camera_preset_label,
        snap.aspect_label,
        snap.emotion_label,
        snap.wind_label,
        snap.active_fx_count,
        snap.ipc_commands_total,
    )
}

#[cfg(test)]
mod tests {
    use vstrem_ipc::IpcResponse;

    use super::format_response;

    #[test]
    fn formats_ack_and_error_responses() -> Result<(), String> {
        let ack = IpcResponse::Ack {
            applied_events: 2,
            message: "applied".to_owned(),
        };
        assert_eq!(format_response(&ack, false)?, "ok (2 events): applied");
        let err = IpcResponse::Error {
            code: "bad".to_owned(),
            message: "boom".to_owned(),
        };
        assert_eq!(format_response(&err, false)?, "error [bad]: boom");
        Ok(())
    }
}
