//! `clap` CLI configuration and path resolution for `vstrem-camd`.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use clap::Parser;
use vstrem_ipc::DEFAULT_OSC_PORT;

/// Default ONNX face landmark / blendshape model filename inside `--model-dir`.
pub const DEFAULT_MODEL_FILENAME: &str = "face_landmarker.onnx";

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
    #[arg(long, default_value_t = 1.0)]
    pub min_cutoff: f32,
    /// 1€ filter speed coefficient (higher = lower lag on fast motion).
    #[arg(long, default_value_t = 0.007)]
    pub beta: f32,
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
        assert_eq!(args.width, 1280);
        assert_eq!(args.height, 720);
        assert_eq!(args.fps, 60);
        assert_eq!(args.osc_target.port(), 39540);
        assert!(args.no_mirror);
        assert!(args.synthetic);
        assert_eq!(args.max_frames, Some(10));
        assert_eq!(default_osc_target().port(), 39539);
        assert_eq!(
            resolve_model_dir(Some(Path::new("/opt/models"))),
            PathBuf::from("/opt/models")
        );
    }
}
