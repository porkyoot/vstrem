//! Async `vstrem-camd` tracking runner wiring `FrameSource` -> `FaceEstimator` ->
//! `TrackingPipeline` -> VMC OSC UDP socket with structured `tracing` & `--dump-debug` observability.

use std::time::{Duration, Instant};

use tokio::net::UdpSocket;
use vstrem_core::tracking::{BlendshapeCurve, OneEuroParams, PoseConfig, TrackingPipeline};

use crate::backends::build_backends;
use crate::cli::CamdArgs;
use crate::debug_probe::DebugProbe;
use crate::debug_server::CamdDebugServer;
use crate::error::CamdError;
use crate::runner_step::{FrameStep, TrackingLoopState, step_with_deps};

/// Runtime summary returned when `run_camd` exits cleanly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CamdRunStats {
    /// Total frames captured and processed.
    pub frames_processed: u64,
    /// Total VMC OSC UDP bundles successfully emitted.
    pub packets_sent: u64,
}

fn build_pipeline(args: &CamdArgs) -> TrackingPipeline {
    TrackingPipeline::new(
        PoseConfig {
            mirror_x: !args.no_mirror,
            ..PoseConfig::default()
        },
        OneEuroParams::new(args.min_cutoff, args.beta, 1.0),
        BlendshapeCurve {
            threshold: args.blendshape_deadzone,
            sensitivity: args.blendshape_gain,
        },
    )
}

/// Runs the `vstrem-camd` tracking daemon loop until `max_frames` is reached or `Ctrl+C` fires.
///
/// # Errors
///
/// Returns [`CamdError`] if device/model initialization, debug dump setup, or UDP socket binding fails.
pub async fn run_camd(args: &CamdArgs) -> Result<CamdRunStats, CamdError> {
    let mut backends = build_backends(args)?;
    let probe = args
        .dump_debug
        .as_deref()
        .map(|dir| {
            backends.estimator.set_debug_capture(true);
            DebugProbe::create(dir, &backends.estimator.model_io())
        })
        .transpose()?;
    let mut pipeline = build_pipeline(args);
    let bind_addr = if args.osc_target.is_ipv6() {
        "[::1]:0"
    } else {
        "127.0.0.1:0"
    };
    let socket = UdpSocket::bind(bind_addr)
        .await
        .map_err(|e| CamdError::Osc(format!("bind UDP socket: {e}")))?;
    let debug_server = args
        .debug
        .resolve()
        .map(CamdDebugServer::start)
        .transpose()?;
    let started = Instant::now();
    let mut ctx = TrackingLoopState {
        backends: &mut backends,
        pipeline: &mut pipeline,
        probe,
        debug_server,
        hold_frames: 0,
        mirror_x: !args.no_mirror,
        synthetic: args.synthetic,
    };
    let stats = run_tracking_loop(args, &mut ctx, &socket).await?;
    if let Some(srv) = ctx.debug_server.take() {
        srv.shutdown();
    }
    log_shutdown_summary(stats, started);
    Ok(stats)
}

async fn run_tracking_loop(
    args: &CamdArgs,
    ctx: &mut TrackingLoopState<'_>,
    socket: &UdpSocket,
) -> Result<CamdRunStats, CamdError> {
    let period_ms = 1000_u64 / u64::from(args.fps.clamp(1, 120));
    let mut ticker = tokio::time::interval(Duration::from_millis(period_ms));
    let started = Instant::now();
    let mut stats = CamdRunStats {
        frames_processed: 0,
        packets_sent: 0,
    };
    let mut face_acquired = false;
    loop {
        tokio::select! {
            _ = ticker.tick() => {
                let now_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                let frame_idx = stats.frames_processed.saturating_add(1);
                let step = step_with_deps(ctx, frame_idx, now_ms)?;
                face_acquired = log_face_transition(face_acquired, step.as_ref());
                stats.frames_processed = frame_idx;
                if let Some(bytes) = step.and_then(|s| s.osc_bytes) {
                    if let Err(err) = socket.send_to(&bytes, args.osc_target).await {
                        tracing::warn!(error = %err, "camd_osc_send_failed");
                    } else {
                        stats.packets_sent = stats.packets_sent.saturating_add(1);
                    }
                }
                if let Some(limit) = args.max_frames && stats.frames_processed >= limit {
                    break;
                }
            }
            _ = tokio::signal::ctrl_c() => break,
        }
    }
    Ok(stats)
}

fn log_shutdown_summary(stats: CamdRunStats, started: Instant) {
    let elapsed_s = started.elapsed().as_secs_f32().max(0.001);
    let frames_clamped =
        u32::try_from(stats.frames_processed.min(u64::from(u32::MAX))).unwrap_or(u32::MAX);
    let effective_fps = f64::from(frames_clamped) / f64::from(elapsed_s);
    tracing::info!(
        frames = stats.frames_processed,
        packets = stats.packets_sent,
        effective_fps = format_args!("{effective_fps:.1}"),
        "vstrem_camd_stopped"
    );
}

fn log_face_transition(was_acquired: bool, step: Option<&FrameStep>) -> bool {
    match (was_acquired, step) {
        (false, Some(s)) => {
            tracing::info!(
                confidence = s.confidence,
                capture_ms = s.capture_ms,
                infer_ms = s.infer_ms,
                "camd_face_acquired"
            );
            true
        }
        (true, None) => {
            tracing::info!("camd_face_lost");
            false
        }
        (_, Some(_)) => true,
        (false, None) => false,
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::{CamdRunStats, run_camd};
    use crate::cli::CamdArgs;
    use crate::error::CamdError;

    #[tokio::test]
    async fn synthetic_runner_emits_bounded_vmc_frames() -> Result<(), CamdError> {
        let args = CamdArgs::parse_from([
            "vstrem-camd",
            "--synthetic",
            "--no-debug-socket",
            "--fps",
            "120",
            "--max-frames",
            "3",
        ]);
        let stats = run_camd(&args).await?;
        assert_eq!(
            stats,
            CamdRunStats {
                frames_processed: 3,
                packets_sent: 3,
            }
        );
        Ok(())
    }
}
