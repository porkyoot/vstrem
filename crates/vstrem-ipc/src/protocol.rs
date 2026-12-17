//! Versioned Unix socket IPC request/response protocol types.

use serde::{Deserialize, Serialize};
use vstrem_domain::AppState;

/// Wire protocol version enforced on every [`IpcRequest`].
pub const PROTOCOL_VERSION: u32 = 1;

/// Maximum permitted serialized frame length in bytes (`1 MiB`).
pub const MAX_FRAME_BYTES: usize = 1_048_576;

/// Versioned envelope sent from `vstremctl` (CLI / TUI / MCP) to `vstrem`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IpcRequest {
    /// Wire protocol version (must equal [`PROTOCOL_VERSION`]).
    pub version: u32,
    /// Typed control or inspection command.
    pub command: IpcCommand,
}

impl IpcRequest {
    /// Creates a versioned [`IpcRequest`] wrapping `command`.
    #[must_use]
    pub const fn new(command: IpcCommand) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            command,
        }
    }
}

/// Typed control and observability commands accepted by the `vstrem` runtime.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IpcCommand {
    /// Query full deterministic [`AppState`] and live [`RuntimeMetrics`].
    GetStatus,
    /// Load a `.vrm` avatar file from disk.
    AvatarLoad {
        /// Filesystem path ending in `.vrm`.
        path: String,
    },
    /// Recall camera preset slot `1..=8`.
    CameraPreset {
        /// One-based slot number in `1..=8`.
        slot: u8,
    },
    /// Save current camera pose into slot `1..=8`.
    CameraSave {
        /// One-based slot number in `1..=8`.
        slot: u8,
    },
    /// Orbit camera by yaw/pitch degrees and optional distance delta in meters.
    CameraOrbit {
        /// Horizontal yaw delta in degrees.
        yaw_deg: f32,
        /// Vertical pitch delta in degrees.
        pitch_deg: f32,
        /// Radial distance delta in meters.
        dist_delta_m: f32,
    },
    /// Set vertical camera FOV in degrees (`10..=120`).
    CameraFov {
        /// Vertical field of view in degrees.
        degrees: f32,
    },
    /// Set stage framing aspect ratio (`16:9`, `9:16`, `1:1`, `4:3`).
    CameraAspect {
        /// Aspect ratio string token.
        preset: String,
    },
    /// Set VRM emotion preset (`neutral`, `happy`, `angry`, `sad`, `relaxed`, `surprised`).
    ExpressionSet {
        /// Emotion preset name.
        preset: String,
        /// Optional normalized weight in `[0.0, 1.0]` (defaults to `1.0`).
        weight: Option<f32>,
    },
    /// Set or clear manual wink override (`left`, `right`, `none`).
    ExpressionWink {
        /// Wink side name.
        side: String,
    },
    /// Enable or disable deterministic auto-blink.
    ExpressionBlink {
        /// Whether auto-blink is active.
        enabled: bool,
    },
    /// Configure procedural breathing cadence (BPM) and chest amplitude (`0..=1`).
    MotionBreathing {
        /// Breaths per minute in `[3.0, 120.0]`.
        bpm: f32,
        /// Normalized breathing amplitude in `[0.0, 1.0]`.
        amplitude: f32,
    },
    /// Recalibrate 6DoF avatar pose targets to neutral identity.
    MotionRecalibrate,
    /// Select biological face-tracking profile (`lifelike`, `raw`, `cinematic`).
    TrackingProfile {
        /// Profile name (`lifelike`, `raw`, `cinematic`).
        profile: String,
    },
    /// Enable or disable deterministic physiological micro-saccades.
    TrackingSaccades {
        /// Whether micro-saccades are active when eye gaze is untracked.
        enabled: bool,
    },
    /// Configure palpebral fissure eyelid-follows-gaze coupling strength (`0..=1`).
    TrackingEyelidCoupling {
        /// Coupling strength in `[0.0, 1.0]`.
        weight: f32,
    },
    /// Query live face-tracking protocol, avatar rig capability tier, and channel status.
    TrackingStatus,
    /// Configure directional wind and gust turbulence.
    WindSet {
        /// Whether directional wind is enabled.
        enabled: bool,
        /// Wind azimuth angle in degrees.
        angle_deg: f32,
        /// Normalized wind force in `[0.0, 1.0]`.
        force: f32,
        /// Normalized gust strength in `[0.0, 1.0]`.
        gust: f32,
    },
    /// Enable or disable CIELAB ambient screen-color synchronization.
    LightAmbient {
        /// Whether ambient screen-color sync is active.
        enabled: bool,
        /// Optional blend intensity in `[0.0, 1.0]` (defaults to `0.5`).
        intensity: Option<f32>,
    },
    /// Trigger a timed CIELAB lighting effect (`flash` or `neon`).
    LightEffect {
        /// Effect kind (`flash` or `neon`).
        kind: String,
    },
    /// Toggle visibility of a bone-attached prop by ID.
    PropToggle {
        /// Prop identifier.
        id: String,
        /// Explicit visibility override, or `None` to flip current state.
        visible: Option<bool>,
    },
    /// Spawn an autonomous Stage FX alert (`confetti`, `hearts`, `sparkles`).
    FxSpawn {
        /// Stage FX kind name.
        kind: String,
        /// Optional time-to-live in milliseconds (defaults to `3000`).
        ttl_ms: Option<u32>,
    },
    /// Clear all active autonomous Stage FX alerts.
    FxClear,
    /// Select peripheral rig mode (`auto`, `gamepad`, `kbm`, `none`).
    RigMode {
        /// Peripheral rig mode name.
        mode: String,
    },
    /// Dynamically reload `tracing` / `tui-logger` verbosity level.
    LogLevel {
        /// Level keyword (`trace`, `debug`, `info`, `warn`, `error`).
        level: String,
        /// Optional crate/module target filter.
        target: Option<String>,
    },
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
    use super::{IpcCommand, IpcRequest, PROTOCOL_VERSION};

    #[test]
    fn ipc_request_sets_current_protocol_version() {
        let req = IpcRequest::new(IpcCommand::GetStatus);
        assert_eq!(req.version, PROTOCOL_VERSION);
        assert_eq!(req.command, IpcCommand::GetStatus);
    }
}
