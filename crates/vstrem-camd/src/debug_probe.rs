//! `--dump-debug <DIR>` instrumentation writer (`model_io.json`, `trace.csv`, and PNG snapshots).

use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use glam::{EulerRot, Mat4, Quat};
use vstrem_core::tracking::{TrackedFaceFrame, blendshape_index};
use vstrem_domain::ArkitBlendshape;

use crate::capture::RgbFrame;
use crate::debug_snapshot::write_debug_png_pair;
use crate::error::CamdError;
use crate::estimator::DebugInferenceSample;
use crate::landmarks::RawFaceEstimate;
use crate::onnx_format::{CoordScale, ModelIoSummary};
use crate::preprocess::FaceRoi;

/// Canonical CSV header for `--dump-debug <DIR>/trace.csv`.
pub const TRACE_CSV_HEADER: &str = "frame,now_ms,capture_ms,infer_ms,coord_scale,raw_min,raw_max,presence_raw,confidence,roi_x,roi_y,roi_w,roi_h,raw_yaw_deg,raw_pitch_deg,raw_roll_deg,filt_yaw_deg,filt_pitch_deg,filt_roll_deg,jaw_open,blink_l,blink_r";

/// Per-frame telemetry payload passed to [`DebugProbe::record`].
pub struct DebugFrameRecord<'a> {
    /// 1-indexed frame sequence number.
    pub frame_idx: u64,
    /// Monotonic capture timestamp in milliseconds.
    pub now_ms: u64,
    /// Camera capture duration in milliseconds.
    pub capture_ms: u64,
    /// Inference duration in milliseconds.
    pub infer_ms: u64,
    /// Captured `RGB8` camera frame.
    pub frame: &'a RgbFrame,
    /// Raw estimator output prior to filtering (`None` if no face detected).
    pub raw: Option<&'a RawFaceEstimate>,
    /// Filtered `TrackedFaceFrame` output (`None` if rejected or missing).
    pub tracked: Option<&'a TrackedFaceFrame>,
    /// Optional ONNX-level debug telemetry sample.
    pub sample: Option<&'a DebugInferenceSample>,
}

/// Active `--dump-debug` session writing `model_io.json`, `trace.csv`, and annotated PNGs.
pub struct DebugProbe {
    dir: PathBuf,
    csv: BufWriter<fs::File>,
    low_conf_captured: bool,
}

impl DebugProbe {
    /// Creates `<dir>`, writes `model_io.json`, and opens `trace.csv` with its header row.
    ///
    /// # Errors
    ///
    /// Returns [`CamdError::DebugIo`] if directory creation or file writing fails.
    pub fn create(dir: &Path, model_io: &ModelIoSummary) -> Result<Self, CamdError> {
        fs::create_dir_all(dir)
            .map_err(|e| CamdError::DebugIo(format!("create {}: {e}", dir.display())))?;
        let json = serde_json::to_string_pretty(model_io)
            .map_err(|e| CamdError::DebugIo(format!("serialize model_io.json: {e}")))?;
        fs::write(dir.join("model_io.json"), json)
            .map_err(|e| CamdError::DebugIo(format!("write model_io.json: {e}")))?;
        let file = fs::File::create(dir.join("trace.csv"))
            .map_err(|e| CamdError::DebugIo(format!("create trace.csv: {e}")))?;
        let mut csv = BufWriter::new(file);
        writeln!(csv, "{TRACE_CSV_HEADER}")
            .map_err(|e| CamdError::DebugIo(format!("write trace.csv header: {e}")))?;
        csv.flush()
            .map_err(|e| CamdError::DebugIo(format!("flush trace.csv header: {e}")))?;
        Ok(Self {
            dir: dir.to_path_buf(),
            csv,
            low_conf_captured: false,
        })
    }

    /// Appends one CSV row and writes full/crop annotated PNGs on frames `1`, `15`, `30`,
    /// or the first frame with `confidence < 0.5`.
    ///
    /// # Errors
    ///
    /// Returns [`CamdError::DebugIo`] if CSV or PNG writing fails.
    pub fn record(&mut self, rec: &DebugFrameRecord<'_>) -> Result<(), CamdError> {
        write_csv_row(&mut self.csv, rec)?;
        let confidence = rec.raw.map_or(0.0, |r| r.confidence);
        let is_scheduled = matches!(rec.frame_idx, 1 | 15 | 30);
        let is_first_low_conf = !self.low_conf_captured && confidence < 0.5;
        if is_scheduled || is_first_low_conf {
            if is_first_low_conf {
                self.low_conf_captured = true;
            }
            write_debug_png_pair(&self.dir, rec.frame_idx, rec.frame, rec.sample)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Default)]
struct EulerDeg {
    yaw: f32,
    pitch: f32,
    roll: f32,
}

#[derive(Clone, Copy, Default)]
struct ExprSnapshot {
    jaw: f32,
    blink_l: f32,
    blink_r: f32,
}

#[derive(Clone, Copy)]
struct RawTensorMetrics {
    min: f32,
    max: f32,
    presence: f32,
}

fn quat_euler_deg(rot: Quat) -> EulerDeg {
    let angles = rot.to_euler(EulerRot::YXZ);
    EulerDeg {
        yaw: angles.0.to_degrees(),
        pitch: angles.1.to_degrees(),
        roll: angles.2.to_degrees(),
    }
}

fn mat_euler_deg(mat: Mat4) -> EulerDeg {
    let srt = mat.to_scale_rotation_translation();
    quat_euler_deg(srt.1)
}

const fn extract_expressions(rec: &DebugFrameRecord<'_>) -> ExprSnapshot {
    if let Some(tracked) = rec.tracked {
        return ExprSnapshot {
            jaw: tracked.blendshape(ArkitBlendshape::JawOpen).get(),
            blink_l: tracked.blendshape(ArkitBlendshape::EyeBlinkLeft).get(),
            blink_r: tracked.blendshape(ArkitBlendshape::EyeBlinkRight).get(),
        };
    }
    if let Some(raw) = rec.raw {
        return ExprSnapshot {
            jaw: raw.blendshapes[blendshape_index(ArkitBlendshape::JawOpen)],
            blink_l: raw.blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkLeft)],
            blink_r: raw.blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkRight)],
        };
    }
    ExprSnapshot {
        jaw: 0.0,
        blink_l: 0.0,
        blink_r: 0.0,
    }
}

fn extract_raw_metrics(rec: &DebugFrameRecord<'_>) -> RawTensorMetrics {
    rec.sample.map_or_else(
        || RawTensorMetrics {
            min: 0.0,
            max: 0.0,
            presence: rec.raw.map_or(0.0, |r| r.confidence),
        },
        |s| RawTensorMetrics {
            min: s.raw_stats.min,
            max: s.raw_stats.max,
            presence: s.presence_raw,
        },
    )
}

fn resolve_trace_roi(rec: &DebugFrameRecord<'_>) -> FaceRoi {
    rec.sample
        .and_then(|s| s.next_roi.or(s.roi_used))
        .unwrap_or(FaceRoi {
            x: 0,
            y: 0,
            width: rec.frame.width,
            height: rec.frame.height,
        })
}

fn write_csv_row(
    csv: &mut BufWriter<fs::File>,
    rec: &DebugFrameRecord<'_>,
) -> Result<(), CamdError> {
    let coord_scale = rec
        .sample
        .map_or(CoordScale::Normalized, |s| s.coord_scale)
        .as_str();
    let metrics = extract_raw_metrics(rec);
    let confidence = rec.raw.map_or(0.0, |r| r.confidence);
    let roi = resolve_trace_roi(rec);
    let raw_e = rec
        .raw
        .map_or_else(EulerDeg::default, |r| mat_euler_deg(r.transform));
    let filt_e = rec
        .tracked
        .map_or_else(EulerDeg::default, |t| quat_euler_deg(t.head_rotation));
    let expr = extract_expressions(rec);

    writeln!(
        csv,
        "{},{},{},{},{coord_scale},{:.5},{:.5},{:.5},{confidence:.5},{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.4},{:.4},{:.4}",
        rec.frame_idx,
        rec.now_ms,
        rec.capture_ms,
        rec.infer_ms,
        metrics.min,
        metrics.max,
        metrics.presence,
        roi.x,
        roi.y,
        roi.width,
        roi.height,
        raw_e.yaw,
        raw_e.pitch,
        raw_e.roll,
        filt_e.yaw,
        filt_e.pitch,
        filt_e.roll,
        expr.jaw,
        expr.blink_l,
        expr.blink_r,
    )
    .map_err(|e| CamdError::DebugIo(format!("write trace.csv row: {e}")))?;
    csv.flush()
        .map_err(|e| CamdError::DebugIo(format!("flush trace.csv row: {e}")))
}

#[cfg(test)]
mod tests {
    use super::{CamdError, DebugProbe, ModelIoSummary, TRACE_CSV_HEADER};

    #[test]
    fn creates_model_io_json_and_csv_header() -> Result<(), CamdError> {
        let dir = std::env::temp_dir().join(format!("vstrem_probe_unit_{}", std::process::id()));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| CamdError::DebugIo(e.to_string()))?;
        }
        let _probe = DebugProbe::create(&dir, &ModelIoSummary::synthetic())?;
        let csv = std::fs::read_to_string(dir.join("trace.csv"))
            .map_err(|e| CamdError::DebugIo(e.to_string()))?;
        assert_eq!(csv.trim(), TRACE_CSV_HEADER);
        std::fs::remove_dir_all(&dir).map_err(|e| CamdError::DebugIo(e.to_string()))?;
        Ok(())
    }
}
