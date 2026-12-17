//! Async `vstrem-camd` tracking runner wiring `FrameSource` -> `FaceEstimator` ->
//! `TrackingPipeline` -> VMC OSC UDP socket with structured `tracing` observability.

use std::time::{Duration, Instant};

use tokio::net::UdpSocket;
use vstrem_adapters::encode_vmc_frame_bytes;
use vstrem_core::tracking::{BlendshapeCurve, OneEuroParams, PoseConfig, TrackingPipeline};

use crate::capture::{FrameSource, SyntheticFrameSource, V4l2FrameSource};
use crate::cli::{CamdArgs, resolve_device_path, resolve_model_dir};
use crate::error::CamdError;
use crate::estimator::{FaceEstimator, OnnxFaceEstimator};
use crate::synthetic::SyntheticFaceEstimator;

/// Runtime summary returned when `run_camd` exits cleanly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CamdRunStats {
    /// Total frames captured and processed.
    pub frames_processed: u64,
    /// Total VMC OSC UDP bundles successfully emitted.
    pub packets_sent: u64,
}

/// Runs the `vstrem-camd` tracking daemon loop until `max_frames` is reached or `Ctrl+C` fires.
///
/// # Errors
///
/// Returns [`CamdError`] if device/model initialization or UDP socket binding fails.
pub async fn run_camd(args: &CamdArgs) -> Result<CamdRunStats, CamdError> {
    let mut backends = build_backends(args)?;
    let mut pipeline = TrackingPipeline::new(
        PoseConfig {
            mirror_x: !args.no_mirror,
            ..PoseConfig::default()
        },
        OneEuroParams::new(args.min_cutoff, args.beta, 1.0),
        BlendshapeCurve::default(),
    );
    let bind_addr = if args.osc_target.is_ipv6() {
        "[::1]:0"
    } else {
        "127.0.0.1:0"
    };
    let socket = UdpSocket::bind(bind_addr)
        .await
        .map_err(|e| CamdError::Osc(format!("bind UDP socket: {e}")))?;
    let fps = args.fps.clamp(1, 120);
    tracing::info!(
        osc_target = %args.osc_target,
        fps,
        synthetic = args.synthetic,
        mirror_x = !args.no_mirror,
        "vstrem_camd_started"
    );
    let started = Instant::now();
    let stats = run_tracking_loop(args, &mut backends, &mut pipeline, &socket).await?;
    log_shutdown_summary(stats, started);
    Ok(stats)
}

async fn run_tracking_loop(
    args: &CamdArgs,
    backends: &mut TrackingBackends,
    pipeline: &mut TrackingPipeline,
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
                let step = step_tracking_frame(
                    backends.source.as_mut(),
                    backends.estimator.as_mut(),
                    pipeline,
                    now_ms,
                )?;
                face_acquired = log_face_transition(face_acquired, step.as_ref());
                stats.frames_processed = stats.frames_processed.saturating_add(1);
                if let Some(bytes) = step.and_then(|s| s.osc_bytes) {
                    if let Err(err) = socket.send_to(&bytes, args.osc_target).await {
                        tracing::warn!(error = %err, "camd_osc_send_failed");
                    } else {
                        stats.packets_sent = stats.packets_sent.saturating_add(1);
                    }
                }
                if let Some(limit) = args.max_frames
                    && stats.frames_processed >= limit
                {
                    break;
                }
            }
            _ = tokio::signal::ctrl_c() => {
                break;
            }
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

struct FrameStep {
    confidence: f32,
    capture_ms: u64,
    infer_ms: u64,
    osc_bytes: Option<Vec<u8>>,
}

fn step_tracking_frame(
    source: &mut dyn FrameSource,
    estimator: &mut dyn FaceEstimator,
    pipeline: &mut TrackingPipeline,
    now_ms: u64,
) -> Result<Option<FrameStep>, CamdError> {
    let cap_t0 = Instant::now();
    let frame = source.next_frame(now_ms)?;
    let capture_ms = u64::try_from(cap_t0.elapsed().as_millis()).unwrap_or(u64::MAX);

    let inf_t0 = Instant::now();
    let estimate = estimator.estimate(&frame)?;
    let infer_ms = u64::try_from(inf_t0.elapsed().as_millis()).unwrap_or(u64::MAX);

    let Some(raw) = estimate else {
        return Ok(None);
    };
    let osc_bytes = pipeline
        .process_raw(raw.transform, &raw.blendshapes, raw.confidence, now_ms)
        .map(|tracked| {
            encode_vmc_frame_bytes(&tracked)
                .map_err(|e| CamdError::Osc(format!("encode VMC bundle: {e}")))
        })
        .transpose()?;
    Ok(Some(FrameStep {
        confidence: raw.confidence,
        capture_ms,
        infer_ms,
        osc_bytes,
    }))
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
        (_, Some(s)) => {
            tracing::trace!(
                confidence = s.confidence,
                capture_ms = s.capture_ms,
                infer_ms = s.infer_ms,
                "camd_frame_tracked"
            );
            true
        }
        (false, None) => false,
    }
}

struct TrackingBackends {
    source: Box<dyn FrameSource>,
    estimator: Box<dyn FaceEstimator>,
}

fn build_backends(args: &CamdArgs) -> Result<TrackingBackends, CamdError> {
    if args.synthetic {
        return Ok(TrackingBackends {
            source: Box::new(SyntheticFrameSource::new(args.width, args.height)),
            estimator: Box::new(SyntheticFaceEstimator),
        });
    }
    let model_dir = resolve_model_dir(args.model_dir.as_deref());
    let estimator = OnnxFaceEstimator::load(&model_dir)?;
    let dev_path = resolve_device_path(&args.device);
    let source = V4l2FrameSource::open(&dev_path, args.width, args.height)?;
    Ok(TrackingBackends {
        source: Box::new(source),
        estimator: Box::new(estimator),
    })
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
