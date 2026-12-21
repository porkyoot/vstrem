//! `clap` CLI configuration and path resolution for `vstrem-camd`.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use clap::{Args, Parser};
use vstrem_ipc::{DEFAULT_OSC_PORT, default_camd_debug_socket_path};

use crate::roi_tracker::DEFAULT_MIN_CONFIDENCE;

/// Default ONNX face landmark / blendshape model filename inside `--model-dir`.
pub const DEFAULT_MODEL_FILENAME: &str = "face_landmarker.onnx";

/// Passive Unix debug socket CLI options (flattened into [`CamdArgs`]).
#[derive(Debug, Clone, Args)]
pub struct DebugSocketArgs {
    /// Override the passive `0o600` debug Unix socket path (default: `$XDG_RUNTIME_DIR/vstrem-camd-debug.sock`).
    #[arg(long)]
    pub debug_socket: Option<PathBuf>,
    /// Disable the passive `0o600` debug Unix socket completely.
    #[arg(long, default_value_t = false)]
    pub no_debug_socket: bool,
}

impl DebugSocketArgs {
    /// Resolves the active debug socket path, or `None` when `--no-debug-socket` is set.
    #[must_use]
    pub fn resolve(&self) -> Option<PathBuf> {
        if self.no_debug_socket {
            return None;
        }
        Some(
            self.debug_socket
                .clone()
                .unwrap_or_else(default_camd_debug_socket_path),
        )
    }
}

/// Command-line arguments for `vstrem-camd` (headless webcam -> ONNX -> UDP OSC/VMC).
#[derive(Debug, Clone, Parser)]
#[command(
    name = "vstrem-camd",
    version,
    about = "Low-latency CPU webcam face tracker emitting VMC OSC UDP bundles"
)]
pub struct CamdArgs {
    /// Linux V4L2 camera index (e.g. `0`) or device path (e.g. `/dev/video0`).
    #[arg(long, default_value = "/dev/video0")]
    pub device: String,
    /// Requested capture width in pixels.
    #[arg(long, default_value_t = 640)]
    pub width: u32,
    /// Requested capture height in pixels.
    #[arg(long, default_value_t = 480)]
    pub height: u32,
    /// Target tracking frame rate in Hz.
    #[arg(long, default_value_t = 30)]
    pub fps: u32,
    /// Destination UDP socket address for VMC OSC bundles.
    #[arg(long, alias = "target", default_value_t = default_osc_target())]
    pub osc_target: SocketAddr,
    /// Directory containing ONNX face-tracking models (defaults to `$XDG_DATA_HOME/vstrem/models`).
    #[arg(long)]
    pub model_dir: Option<PathBuf>,
    /// 1€ filter minimum cutoff frequency in Hz (lower = smoother at rest).
    #[arg(long, default_value_t = 0.45)]
    pub min_cutoff: f32,
    /// 1€ filter speed coefficient (higher = lower lag on fast motion).
    #[arg(long, default_value_t = 0.04)]
    pub beta: f32,
    /// Blendshape deadzone threshold in `[0.0, 0.95]` below which raw scores clamp to `0.0`.
    #[arg(long, default_value_t = 0.04)]
    pub blendshape_deadzone: f32,
    /// Linear blendshape sensitivity gain applied above `--blendshape-deadzone`.
    #[arg(long, default_value_t = 1.10)]
    pub blendshape_gain: f32,
    /// Minimum face detection confidence accepted by the anatomical sanity gate.
    #[arg(long, default_value_t = DEFAULT_MIN_CONFIDENCE)]
    pub min_confidence: f32,
    /// Disable horizontal mirroring (default mirrors webcam naturally).
    #[arg(long, default_value_t = false)]
    pub no_mirror: bool,
    /// Run deterministic headless sine-wave pose + blink/speech generator without a webcam.
    #[arg(long, alias = "mock", default_value_t = false)]
    pub synthetic: bool,
    /// Optional maximum number of frames to emit before exiting cleanly.
    #[arg(long)]
    pub max_frames: Option<u64>,
    /// Optional `0o600` Unix socket path publishing live preview frames to `vstrem` without double V4L2 locks.
    #[arg(long)]
    pub preview_socket: Option<PathBuf>,
    /// Optional output directory for `--dump-debug` (`model_io.json`, `trace.csv`, and annotated PNGs).
    #[arg(long)]
    pub dump_debug: Option<PathBuf>,
    /// Passive live face-mesh debug socket options (`--debug-socket`, `--no-debug-socket`).
    #[command(flatten)]
    pub debug: DebugSocketArgs,
}

const fn default_osc_target() -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), DEFAULT_OSC_PORT)
}

/// Resolves a numeric camera index (e.g. `"0"`) or explicit device path into a `/dev/videoN` path.
#[must_use]
pub fn resolve_device_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if !trimmed.is_empty() && trimmed.chars().all(|c| c.is_ascii_digit()) {
        PathBuf::from(format!("/dev/video{trimmed}"))
    } else {
        PathBuf::from(trimmed)
    }
}

/// Resolves the ONNX model directory from `--model-dir`, `$XDG_DATA_HOME`, or `$HOME/.local/share`.
#[must_use]
pub fn resolve_model_dir(explicit: Option<&Path>) -> PathBuf {
    if let Some(dir) = explicit {
        return dir.to_path_buf();
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg).join("vstrem").join("models");
    }
    let home = match std::env::var("HOME") {
        Ok(val) if !val.trim().is_empty() => PathBuf::from(val),
        Ok(_) | Err(_) => PathBuf::from("/tmp"),
    };
    home.join(".local")
        .join("share")
        .join("vstrem")
        .join("models")
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use clap::Parser;

    use super::{CamdArgs, default_osc_target, resolve_device_path, resolve_model_dir};

    #[test]
    fn defaults_use_vtuber_one_euro_and_blendshape_curve() {
        let defaults = CamdArgs::parse_from(["vstrem-camd"]);
        assert!((defaults.min_cutoff - 0.45).abs() < 1e-6);
        assert!((defaults.beta - 0.04).abs() < 1e-6);
        assert!((defaults.blendshape_deadzone - 0.04).abs() < 1e-6);
        assert!((defaults.blendshape_gain - 1.10).abs() < 1e-6);
    }

    #[test]
    fn parses_cli_flags_and_resolves_device_and_model_paths() {
        let args = CamdArgs::parse_from([
            "vstrem-camd",
            "--device",
            "2",
            "--width",
            "1280",
            "--height",
            "720",
            "--fps",
            "60",
            "--osc-target",
            "127.0.0.1:39540",
            "--min-cutoff",
            "1.5",
            "--beta",
            "0.02",
            "--blendshape-deadzone",
            "0.08",
            "--blendshape-gain",
            "1.35",
            "--no-mirror",
            "--synthetic",
            "--max-frames",
            "10",
        ]);
        assert_eq!(
            resolve_device_path(&args.device),
            PathBuf::from("/dev/video2")
        );
        assert_eq!(
            resolve_device_path("/dev/video4"),
            PathBuf::from("/dev/video4")
        );
        assert_eq!((args.width, args.height), (1280, 720));
        assert_eq!((args.fps, args.osc_target.port()), (60, 39540));
        assert!((args.min_confidence - 0.60).abs() < 1e-6);
        assert!((args.blendshape_deadzone - 0.08).abs() < 1e-6);
        assert!((args.blendshape_gain - 1.35).abs() < 1e-6);
        assert!(args.no_mirror && args.synthetic);
        assert_eq!(args.max_frames, Some(10));
        assert_eq!(default_osc_target().port(), 39539);
        assert_eq!(
            resolve_model_dir(Some(Path::new("/opt/models"))),
            PathBuf::from("/opt/models")
        );
    }
}
