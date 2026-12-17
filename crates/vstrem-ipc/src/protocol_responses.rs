//! IPC response and telemetry feed DTOs returned by `vstrem` over Unix socket.

use serde::{Deserialize, Serialize};
use vstrem_domain::{AppEvent, AppState, StudioRoute};

/// Validated runtime action produced from an [`super::protocol::IpcCommand`].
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
    /// Commit staged draft edits to `live`.
    StageCommit,
    /// Discard staged draft edits.
    StageDiscard,
    /// Switch the active Studio route (`screen-01`..`14`).
    StudioNavigate(StudioRoute),
    /// Fetch status snapshot plus daemon logs with `seq > since_seq`.
    GetTelemetryFeed {
        /// Exclusive lower bound sequence number.
        since_seq: u64,
    },
}

/// Scrubbed daemon log entry streamed over IPC in [`IpcResponse::TelemetryFeed`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetryLogEntry {
    /// Monotonic 1-based sequence number.
    pub seq: u64,
    /// UTC `HH:MM:SS.mmm` timestamp string.
    pub timestamp: String,
    /// Severity keyword (`trace`, `debug`, `info`, `warn`, `error`).
    pub level: String,
    /// Crate/module target path.
    pub target: String,
    /// Sanitized message text.
    pub message: String,
}

/// Live runtime telemetry metrics returned alongside [`AppState`].
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct RuntimeMetrics {
    /// Current rolling frames per second.
    pub fps: f32,
    /// Current rolling frame duration in milliseconds.
    pub frame_time_ms: f32,
    /// Whether the `PipeWire` virtual camera stream is active.
    pub pipewire_active: bool,
    /// Total IPC commands processed since daemon startup.
    pub ipc_commands_total: u64,
    /// Total OSC packets processed since daemon startup.
    pub osc_packets_total: u64,
}

/// Typed response returned by `vstrem` over the Unix IPC socket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum IpcResponse {
    /// Command succeeded and mutated runtime state.
    Ack {
        /// Number of `AppEvent`s applied to `vstrem-core`.
        applied_events: usize,
        /// Short machine-readable summary token.
        message: String,
    },
    /// Full snapshot of deterministic [`AppState`] and [`RuntimeMetrics`].
    Status {
        /// Complete core state snapshot.
        state: Box<AppState>,
        /// Live runtime metrics.
        metrics: RuntimeMetrics,
    },
    /// Compact telemetry snapshot plus incremental daemon log entries since `since_seq`.
    TelemetryFeed {
        /// Complete core `live` state snapshot.
        state: Box<AppState>,
        /// Live runtime metrics.
        metrics: RuntimeMetrics,
        /// New scrubbed log entries with `seq > since_seq`.
        entries: Vec<TelemetryLogEntry>,
        /// Latest sequence number present in the daemon log ring.
        latest_seq: u64,
    },
    /// Command was rejected or failed cleanly without crashing the daemon.
    Error {
        /// Machine-readable error code.
        code: String,
        /// Diagnostic details.
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::{IpcResponse, RuntimeMetrics, TelemetryLogEntry};

    #[test]
    fn telemetry_feed_response_constructs_cleanly() {
        let entry = TelemetryLogEntry {
            seq: 1,
            timestamp: "12:00:00.000".to_owned(),
            level: "info".to_owned(),
            target: "vstrem".to_owned(),
            message: "ok".to_owned(),
        };
        let resp = IpcResponse::TelemetryFeed {
            state: Box::default(),
            metrics: RuntimeMetrics::default(),
            entries: vec![entry],
            latest_seq: 1,
        };
        assert!(matches!(
            resp,
            IpcResponse::TelemetryFeed { latest_seq: 1, .. }
        ));
    }
}
