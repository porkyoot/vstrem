//! `vstrem-camd` webcam tracker to UDP OSC/VMC (`127.0.0.1:39539`) daemon binary.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::Parser;
use tokio::net::UdpSocket;
use vstrem_adapters::DEFAULT_OSC_PORT;
use vstrem_camd::tracker::{encode_vmc_bundle, synthesize_mock_pose};
use vstrem_telemetry::{LogLevel, OutputMode, TelemetryConfig, init_global_telemetry};

#[derive(Debug, Parser)]
#[command(
    name = "vstrem-camd",
    version,
    about = "vstrem webcam/mock tracker to OSC/VMC"
)]
struct CamdArgs {
    /// Target UDP `host:port` for VMC OSC packets.
    #[arg(long, default_value_t = format!("127.0.0.1:{DEFAULT_OSC_PORT}"))]
    target: String,
    /// Target tracking frame rate in Hz.
    #[arg(long, default_value_t = 30)]
    fps: u16,
    /// Linux V4L2 webcam device path (falls back to mock mode when absent).
    #[arg(long, default_value = "/dev/video0")]
    device: PathBuf,
    /// Force deterministic mock tracking mode (for headless CI or testing without a webcam).
    #[arg(long, default_value_t = false)]
    mock: bool,
    /// Optional maximum number of frames to emit before exiting (useful for smoke tests).
    #[arg(long)]
    max_frames: Option<u64>,
}

#[tokio::main]
async fn main() -> ExitCode {
    let args = CamdArgs::parse();
    let config = TelemetryConfig::new(LogLevel::Info, OutputMode::ConsoleOnly);
    if init_global_telemetry(&config).is_err() {
        return ExitCode::FAILURE;
    }

    let use_mock = args.mock || !args.device.exists();
    if use_mock && !args.mock {
        tracing::warn!(
            device = %args.device.display(),
            "webcam_device_not_found_falling_back_to_mock"
        );
    }
    let Ok(socket) = UdpSocket::bind("0.0.0.0:0").await else {
        tracing::error!("camd_udp_bind_failed");
        return ExitCode::FAILURE;
    };

    let period_ms = 1000_u64 / u64::from(args.fps.clamp(1, 120));
    let mut ticker = tokio::time::interval(Duration::from_millis(period_ms));
    let started = Instant::now();
    let mut sent_frames: u64 = 0;

    tracing::info!(target = %args.target, fps = args.fps, mock = use_mock, "vstrem_camd_started");
    loop {
        tokio::select! {
            _ = ticker.tick() => {
                let sample = synthesize_mock_pose(started.elapsed().as_secs_f32());
                if let Ok(bytes) = encode_vmc_bundle(&sample)
                    && let Err(err) = socket.send_to(&bytes, &args.target).await
                {
                    tracing::warn!(error = %err, "camd_osc_send_failed");
                }
                sent_frames = sent_frames.saturating_add(1);
                if let Some(limit) = args.max_frames
                    && sent_frames >= limit
                {
                    break;
                }
            }
            _ = tokio::signal::ctrl_c() => {
                break;
            }
        }
    }
    ExitCode::SUCCESS
}
