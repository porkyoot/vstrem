//! Per-frame capture, inference, 1€ filtering, debug streaming, and `--dump-debug` step logic.

use std::time::Instant;

use vstrem_core::tracking::TrackingPipeline;
use vstrem_ipc::encode_vmc_frame_bytes;

use crate::backends::TrackingBackends;
use crate::debug_frame_builder::{DebugPublishInput, build_and_encode_debug_frame};
use crate::debug_probe::{DebugFrameRecord, DebugProbe};
use crate::debug_server::CamdDebugServer;
use crate::error::CamdError;

pub struct TrackingLoopState<'a> {
    pub backends: &'a mut TrackingBackends,
    pub pipeline: &'a mut TrackingPipeline,
    pub probe: Option<DebugProbe>,
    pub debug_server: Option<CamdDebugServer>,
    pub hold_frames: u32,
    pub mirror_x: bool,
    pub synthetic: bool,
}

pub struct FrameStep {
    pub confidence: f32,
    pub capture_ms: u64,
    pub infer_ms: u64,
    pub osc_bytes: Option<Vec<u8>>,
}

struct CapturedInference {
    frame: crate::capture::RgbFrame,
    estimate: Option<crate::landmarks::RawFaceEstimate>,
    sample: Option<crate::estimator::DebugInferenceSample>,
    capture_ms: u64,
    infer_ms: u64,
    timings_ms: (f32, f32),
}

fn capture_and_estimate(
    state: &mut TrackingLoopState<'_>,
    now_ms: u64,
) -> Result<CapturedInference, CamdError> {
    let cap_t0 = Instant::now();
    let frame = state.backends.source.next_frame(now_ms)?;
    let cap_ms_f32 = cap_t0.elapsed().as_secs_f32() * 1000.0;
    let capture_ms = u64::try_from(cap_t0.elapsed().as_millis()).unwrap_or(u64::MAX);
    if let Some(relay) = state.backends.relay.as_ref() {
        relay.publish_rgb(frame.width, frame.height, &frame.rgb);
    }
    let has_dbg = state
        .debug_server
        .as_ref()
        .is_some_and(CamdDebugServer::has_subscribers);
    state
        .backends
        .estimator
        .set_debug_capture(state.probe.is_some() || has_dbg);
    let inf_t0 = Instant::now();
    let estimate = state.backends.estimator.estimate(&frame)?;
    let infer_ms_f32 = inf_t0.elapsed().as_secs_f32() * 1000.0;
    let infer_ms = u64::try_from(inf_t0.elapsed().as_millis()).unwrap_or(u64::MAX);
    let sample = state.backends.estimator.take_debug_sample();
    Ok(CapturedInference {
        frame,
        estimate,
        sample,
        capture_ms,
        infer_ms,
        timings_ms: (cap_ms_f32, infer_ms_f32),
    })
}

fn emit_debug_and_probe(
    state: &mut TrackingLoopState<'_>,
    rec: &DebugFrameRecord<'_>,
    timings_ms: (f32, f32),
) -> Result<(), CamdError> {
    if let Some(srv) = state.debug_server.as_ref()
        && srv.has_subscribers()
        && let Some(encoded) = build_and_encode_debug_frame(&DebugPublishInput {
            seq: rec.frame_idx,
            capture_ms: timings_ms.0,
            infer_ms: timings_ms.1,
            hold_frames: state.hold_frames,
            mirror_x: state.mirror_x,
            synthetic: state.synthetic,
            frame: rec.frame,
            raw: rec.raw,
            tracked: rec.tracked,
            sample: rec.sample,
        })
    {
        srv.publish_encoded(encoded);
    }
    if let Some(probe) = state.probe.as_mut() {
        probe.record(rec)?;
    }
    Ok(())
}

pub fn step_with_deps(
    state: &mut TrackingLoopState<'_>,
    frame_idx: u64,
    now_ms: u64,
) -> Result<Option<FrameStep>, CamdError> {
    let cap = capture_and_estimate(state, now_ms)?;
    state.hold_frames = if cap.estimate.is_some() {
        0
    } else {
        state.hold_frames.saturating_add(1)
    };
    let tracked = cap.estimate.and_then(|raw| {
        state
            .pipeline
            .process_raw(raw.transform, &raw.blendshapes, raw.confidence, now_ms)
    });
    let rec = DebugFrameRecord {
        frame_idx,
        now_ms,
        capture_ms: cap.capture_ms,
        infer_ms: cap.infer_ms,
        frame: &cap.frame,
        raw: cap.estimate.as_ref(),
        tracked: tracked.as_ref(),
        sample: cap.sample.as_ref(),
    };
    emit_debug_and_probe(state, &rec, cap.timings_ms)?;
    let Some(raw) = cap.estimate else {
        return Ok(None);
    };
    let osc_bytes = tracked
        .map(|t| encode_vmc_frame_bytes(&t).map_err(|e| CamdError::Osc(format!("encode VMC: {e}"))))
        .transpose()?;
    Ok(Some(FrameStep {
        confidence: raw.confidence,
        capture_ms: cap.capture_ms,
        infer_ms: cap.infer_ms,
        osc_bytes,
    }))
}

#[cfg(test)]
mod tests {
    use super::{TrackingLoopState, step_with_deps};

    #[test]
    fn step_with_deps_emits_osc_bytes_and_resets_hold_frames() -> Result<(), crate::error::CamdError>
    {
        let mut backends = crate::backends::TrackingBackends {
            source: Box::new(crate::capture::SyntheticFrameSource::new(64, 48)),
            estimator: Box::new(crate::synthetic::SyntheticFaceEstimator),
            relay: None,
        };
        let mut pipeline = vstrem_core::tracking::TrackingPipeline::new(
            vstrem_core::tracking::PoseConfig::default(),
            vstrem_core::tracking::OneEuroParams::new(0.45, 0.04, 1.0),
            vstrem_core::tracking::BlendshapeCurve::default(),
        );
        let mut state = TrackingLoopState {
            backends: &mut backends,
            pipeline: &mut pipeline,
            probe: None,
            debug_server: None,
            hold_frames: 2,
            mirror_x: true,
            synthetic: true,
        };
        let step = step_with_deps(&mut state, 1, 33)?;
        assert!(step.and_then(|s| s.osc_bytes).is_some());
        assert_eq!(state.hold_frames, 0);
        Ok(())
    }
}
