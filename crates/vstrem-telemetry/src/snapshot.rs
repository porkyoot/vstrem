//! Pure telemetry snapshot projection rendered in the Solarized TUI header.

use vstrem_domain::{AppState, AspectRatioPreset, CameraPresetSlot, EmotionPreset, OscStatus};
use vstrem_tokens::LabColor;

/// Live runtime counters supplied when projecting [`TelemetrySnapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SnapshotMetrics {
    /// Current frames per second.
    pub fps: f32,
    /// Current frame time in milliseconds.
    pub frame_time_ms: f32,
    /// Whether `PipeWire` virtual camera export is active.
    pub pipewire_active: bool,
    /// Total IPC commands handled by the daemon.
    pub ipc_commands_total: u64,
}

/// Pure immutable snapshot rendered in the Solarized TUI header.
#[derive(Debug, Clone, PartialEq)]
pub struct TelemetrySnapshot {
    /// Active `.vrm` filename or `"none"`.
    pub avatar_label: String,
    /// Current frames per second.
    pub fps: f32,
    /// Current frame time in milliseconds.
    pub frame_time_ms: f32,
    /// Human-readable OSC tracking link status.
    pub osc_label: String,
    /// Whether `PipeWire` virtual camera export is active.
    pub pipewire_active: bool,
    /// Active camera preset label (`P1`..`P8` or `free`).
    pub camera_preset_label: String,
    /// Active framing aspect ratio label.
    pub aspect_label: &'static str,
    /// Active emotion preset label.
    pub emotion_label: &'static str,
    /// Wind speed/angle summary.
    pub wind_label: String,
    /// Current ambient light color in CIELAB `L*a*b*`.
    pub ambient_lab: LabColor,
    /// Count of active autonomous Stage FX instances.
    pub active_fx_count: usize,
    /// Total IPC commands handled by the daemon.
    pub ipc_commands_total: u64,
}

impl Default for TelemetrySnapshot {
    fn default() -> Self {
        Self::from_app_state(&AppState::default(), SnapshotMetrics::default())
    }
}

impl TelemetrySnapshot {
    /// Projects a deterministic [`AppState`] and live runtime metrics into a [`TelemetrySnapshot`].
    #[must_use]
    pub fn from_app_state(state: &AppState, metrics: SnapshotMetrics) -> Self {
        let avatar_label = state.avatar_path.as_ref().map_or_else(
            || "none".to_owned(),
            |p| {
                std::path::Path::new(p.as_str())
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(p.as_str())
                    .to_owned()
            },
        );
        let osc_label = match state.motion.osc_status {
            OscStatus::Disconnected => "off".to_owned(),
            OscStatus::Listening { port } => format!("listen:{port}"),
            OscStatus::Receiving { port } => format!("rx:{port}"),
        };
        let camera_preset_label = state
            .camera
            .active_preset
            .map_or_else(|| "free".to_owned(), preset_label);
        let wind_label = if state.wind.enabled {
            format!(
                "{:.0}%@{:.0}deg",
                state.wind.speed.get() * 100.0,
                state.wind.direction_rad.to_degrees()
            )
        } else {
            "off".to_owned()
        };
        Self {
            avatar_label,
            fps: metrics.fps,
            frame_time_ms: metrics.frame_time_ms,
            osc_label,
            pipewire_active: metrics.pipewire_active,
            camera_preset_label,
            aspect_label: aspect_label(state.camera.aspect_ratio),
            emotion_label: emotion_label(state.expression.emotion),
            wind_label,
            ambient_lab: state.lighting.ambient_color,
            active_fx_count: state.stage_fx.active.len(),
            ipc_commands_total: metrics.ipc_commands_total,
        }
    }
}

fn preset_label(slot: CameraPresetSlot) -> String {
    format!("P{}", slot.index() + 1)
}

const fn aspect_label(preset: AspectRatioPreset) -> &'static str {
    match preset {
        AspectRatioPreset::Ultrawide21x9 => "21:9",
        AspectRatioPreset::Widescreen16x9 => "16:9",
        AspectRatioPreset::Vertical9x16 => "9:16",
        AspectRatioPreset::Square1x1 => "1:1",
        AspectRatioPreset::Classic4x3 => "4:3",
    }
}

const fn emotion_label(preset: EmotionPreset) -> &'static str {
    match preset {
        EmotionPreset::Neutral => "neutral",
        EmotionPreset::Happy => "happy",
        EmotionPreset::Angry => "angry",
        EmotionPreset::Sad => "sad",
        EmotionPreset::Relaxed => "relaxed",
        EmotionPreset::Surprised => "surprised",
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::AppState;

    use super::{SnapshotMetrics, TelemetrySnapshot};

    #[test]
    fn projects_default_snapshot_cleanly() {
        let snap = TelemetrySnapshot::from_app_state(
            &AppState::default(),
            SnapshotMetrics {
                fps: 60.0,
                frame_time_ms: 16.6,
                pipewire_active: true,
                ipc_commands_total: 3,
            },
        );
        assert_eq!(snap.avatar_label, "none");
        assert!(snap.pipewire_active);
        assert_eq!(snap.ipc_commands_total, 3);
    }
}
