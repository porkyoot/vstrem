//! ONNX Runtime output tensor extraction into [`RawFaceEstimate`] and [`DebugInferenceSample`].

use glam::{Mat4, Vec3};
use ort::session::SessionOutputs;

use crate::error::CamdError;
use crate::landmarks::{LandmarkDecodeCtx, RawFaceEstimate, decode_mediapipe_landmarks_with_crop};
use crate::onnx_format::{
    CoordScale, MIN_LANDMARK_POINTS, ScoreKind, TensorStats, compute_tensor_stats,
};
use crate::preprocess::{FaceRoi, SquareCrop, TensorLayout};
use crate::roi_tracker::is_anatomically_valid;

/// Per-frame diagnostic sample captured by a [`crate::estimator::FaceEstimator`] when `--dump-debug` is enabled.
#[derive(Debug, Clone)]
pub struct DebugInferenceSample {
    /// Auto-detected landmark coordinate scale (`Normalized` vs `Pixels`).
    pub coord_scale: CoordScale,
    /// Raw primary output tensor statistics.
    pub raw_stats: TensorStats,
    /// Raw face-presence scalar prior to activation.
    pub presence_raw: f32,
    /// Crop ROI active during this inference (`None` = full frame).
    pub roi_used: Option<FaceRoi>,
    /// Next-frame ROI predicted from landmarks.
    pub next_roi: Option<FaceRoi>,
    /// Square input tensor edge length in pixels.
    pub input_size: u32,
    /// Input tensor channel layout (`Nchw` or `Nhwc`).
    pub input_layout: TensorLayout,
    /// Exact `[0.0, 1.0]` crop tensor submitted to ONNX (empty if unavailable).
    pub input_tensor: Vec<f32>,
    /// Crop-local normalized `[0.0, 1.0]` landmarks.
    pub local_points: Vec<Vec3>,
    /// Full-frame reprojected normalized `[0.0, 1.0]` landmarks.
    pub frame_points: Vec<Vec3>,
}

#[derive(Clone, Copy)]
pub struct DecodeFrameSpec {
    pub input_size: u32,
    pub input_layout: TensorLayout,
    pub frame_w: u32,
    pub frame_h: u32,
    pub crop: SquareCrop,
    pub score_kind: ScoreKind,
    pub min_confidence: f32,
    pub capture_debug: bool,
}

pub struct DecodedOnnxOutcome {
    pub estimate: Option<RawFaceEstimate>,
    pub frame_points: Vec<Vec3>,
    pub debug_sample: Option<DebugInferenceSample>,
}

impl DecodedOnnxOutcome {
    const fn empty() -> Self {
        Self {
            estimate: None,
            frame_points: Vec::new(),
            debug_sample: None,
        }
    }
}

#[derive(Clone, Copy)]
struct PrimaryTensor<'a> {
    shape: &'a [i64],
    values: &'a [f32],
}

pub fn decode_onnx_outputs(
    outputs: &SessionOutputs<'_>,
    spec: DecodeFrameSpec,
    input_tensor: Vec<f32>,
) -> Result<DecodedOnnxOutcome, CamdError> {
    if outputs.len() == 0 {
        return Ok(DecodedOnnxOutcome::empty());
    }
    let (shape, primary) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| CamdError::Inference(format!("extract output[0]: {e}")))?;
    if primary.len() >= MIN_LANDMARK_POINTS * 3 {
        let tensor = PrimaryTensor {
            shape: shape.as_ref(),
            values: primary,
        };
        return Ok(decode_landmark_head(outputs, tensor, spec, input_tensor));
    }
    Ok(decode_direct_head(outputs, primary, spec, input_tensor))
}

fn landmark_ctx(spec: DecodeFrameSpec, presence_raw: f32) -> LandmarkDecodeCtx {
    LandmarkDecodeCtx {
        presence_score: presence_raw,
        score_activation: spec.score_kind,
        input_size: crate::preprocess::u32_to_f32(spec.input_size),
        frame_w: spec.frame_w,
        frame_h: spec.frame_h,
        roi: Some(spec.crop.to_clamped_face_roi(spec.frame_w, spec.frame_h)),
    }
}

fn decode_landmark_head(
    outputs: &SessionOutputs<'_>,
    primary: PrimaryTensor<'_>,
    spec: DecodeFrameSpec,
    input_tensor: Vec<f32>,
) -> DecodedOnnxOutcome {
    let presence_raw = extract_first_score(outputs, 1).unwrap_or(4.0);
    let ctx = landmark_ctx(spec, presence_raw);
    let Some(dec) =
        decode_mediapipe_landmarks_with_crop(primary.values, primary.shape, ctx, spec.crop)
    else {
        return DecodedOnnxOutcome::empty();
    };
    let valid = is_anatomically_valid(
        &dec.frame_points,
        dec.estimate.confidence,
        spec.min_confidence,
    );
    let debug_sample = spec.capture_debug.then(|| DebugInferenceSample {
        coord_scale: dec.coord_scale,
        raw_stats: dec.raw_stats,
        presence_raw,
        roi_used: ctx.roi,
        next_roi: if valid { dec.next_roi } else { None },
        input_size: spec.input_size,
        input_layout: spec.input_layout,
        input_tensor,
        local_points: dec.local_points,
        frame_points: dec.frame_points.clone(),
    });
    if !valid {
        return DecodedOnnxOutcome {
            estimate: None,
            frame_points: Vec::new(),
            debug_sample,
        };
    }
    DecodedOnnxOutcome {
        estimate: Some(dec.estimate),
        frame_points: dec.frame_points,
        debug_sample,
    }
}

fn decode_direct_head(
    outputs: &SessionOutputs<'_>,
    primary: &[f32],
    spec: DecodeFrameSpec,
    input_tensor: Vec<f32>,
) -> DecodedOnnxOutcome {
    let confidence = primary.first().copied().unwrap_or(0.0);
    let roi_used = Some(spec.crop.to_clamped_face_roi(spec.frame_w, spec.frame_h));
    let debug_sample = spec.capture_debug.then_some(DebugInferenceSample {
        coord_scale: CoordScale::Normalized,
        raw_stats: compute_tensor_stats(primary),
        presence_raw: confidence,
        roi_used,
        next_roi: None,
        input_size: spec.input_size,
        input_layout: spec.input_layout,
        input_tensor,
        local_points: Vec::new(),
        frame_points: Vec::new(),
    });
    if !confidence.is_finite() || confidence < spec.min_confidence {
        return DecodedOnnxOutcome {
            estimate: None,
            frame_points: Vec::new(),
            debug_sample,
        };
    }
    DecodedOnnxOutcome {
        estimate: Some(RawFaceEstimate {
            transform: extract_mat4(outputs, 2),
            blendshapes: extract_blendshapes(outputs, 1),
            confidence,
        }),
        frame_points: Vec::new(),
        debug_sample,
    }
}

fn extract_first_score(outputs: &SessionOutputs<'_>, idx: usize) -> Option<f32> {
    if outputs.len() <= idx {
        return None;
    }
    outputs[idx]
        .try_extract_tensor::<f32>()
        .ok()
        .and_then(|(_, vals)| vals.first().copied())
}

fn extract_blendshapes(outputs: &SessionOutputs<'_>, idx: usize) -> [f32; 52] {
    let mut blendshapes = [0.0_f32; 52];
    if outputs.len() > idx
        && let Ok((_, scores)) = outputs[idx].try_extract_tensor::<f32>()
    {
        for (dst, &src) in blendshapes.iter_mut().zip(scores.iter()) {
            *dst = src;
        }
    }
    blendshapes
}

fn extract_mat4(outputs: &SessionOutputs<'_>, idx: usize) -> Mat4 {
    if outputs.len() > idx
        && let Ok((_, vals)) = outputs[idx].try_extract_tensor::<f32>()
        && vals.len() >= 16
    {
        let mut cols = [0.0_f32; 16];
        cols.copy_from_slice(&vals[..16]);
        return Mat4::from_cols_array(&cols);
    }
    Mat4::IDENTITY
}

#[cfg(test)]
mod tests {
    use super::DecodedOnnxOutcome;

    #[test]
    fn empty_outcome_carries_no_estimate_points_or_debug_sample() {
        let empty = DecodedOnnxOutcome::empty();
        assert!(empty.estimate.is_none());
        assert_eq!(empty.frame_points.len(), 0);
        assert!(empty.debug_sample.is_none());
    }
}
