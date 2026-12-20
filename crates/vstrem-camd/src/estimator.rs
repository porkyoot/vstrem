//! Face pose & 52 `ARKit` blendshape inference port (`FaceEstimator`) with ONNX Runtime (`ort`)
//! CPU provider (`intra_threads = 2`, ROI tracking).

use std::path::Path;

use glam::Mat4;
use ort::session::{Session, SessionOutputs};
use ort::value::Tensor;

use crate::capture::RgbFrame;
use crate::cli::DEFAULT_MODEL_FILENAME;
use crate::error::CamdError;
use crate::landmarks::{
    LandmarkDecodeCtx, RawFaceEstimate, ScoreActivation, decode_mediapipe_landmarks,
};
use crate::preprocess::{CropSpec, FaceRoi, TensorLayout, crop_and_resize_tensor};

const DEFAULT_MODEL_INPUT_SIZE: u32 = 256;
const ONNX_INTRA_OP_THREADS: usize = 2;

/// Port for face pose and 52 `ARKit` blendshape estimation from an `RGB8` frame.
pub trait FaceEstimator: Send {
    /// Estimates 6DoF head pose and 52 `ARKit` blendshape scores from `frame`.
    /// Returns `Ok(None)` when no face is present in the frame.
    ///
    /// # Errors
    ///
    /// Returns [`CamdError::Inference`] if the inference backend fails.
    fn estimate(&mut self, frame: &RgbFrame) -> Result<Option<RawFaceEstimate>, CamdError>;
}

/// CPU ONNX Runtime [`FaceEstimator`] (`ort`, intra-op threads capped to `2`) with ROI tracking.
pub struct OnnxFaceEstimator {
    session: Session,
    input_size: u32,
    layout: TensorLayout,
    score_activation: ScoreActivation,
    last_roi: Option<FaceRoi>,
}

impl OnnxFaceEstimator {
    /// Loads the ONNX face-landmark/blendshape model from `model_dir` with CPU intra-op threads = 2.
    ///
    /// # Errors
    ///
    /// Returns [`CamdError::MissingModel`] if the ONNX file does not exist, or [`CamdError::Inference`]
    /// if ONNX Runtime fails to initialize.
    pub fn load(model_dir: &Path) -> Result<Self, CamdError> {
        let model_path = model_dir.join(DEFAULT_MODEL_FILENAME);
        if !model_path.is_file() {
            return Err(CamdError::MissingModel { path: model_path });
        }
        let env = ort::init()
            .with_name("vstrem-camd")
            .build()
            .map_err(|e| CamdError::Inference(format!("ort init: {e}")))?;
        let session = Session::builder(&env)
            .map_err(|e| CamdError::Inference(format!("session builder: {e}")))?
            .with_intra_threads(ONNX_INTRA_OP_THREADS)
            .map_err(|e| CamdError::Inference(format!("intra_threads: {e}")))?
            .commit_from_file(&model_path)
            .map_err(|e| CamdError::Inference(format!("load {}: {e}", model_path.display())))?;
        let (input_size, layout) = detect_input_spec(&session);
        let score_activation = session
            .outputs()
            .get(1)
            .map_or(ScoreActivation::Logit, |o| {
                ScoreActivation::from_output_name(o.name())
            });
        Ok(Self {
            session,
            input_size,
            layout,
            score_activation,
            last_roi: None,
        })
    }
}

fn detect_input_spec(session: &Session) -> (u32, TensorLayout) {
    let Some(shape) = session
        .inputs()
        .first()
        .and_then(|input| input.dtype().tensor_shape())
    else {
        return (DEFAULT_MODEL_INPUT_SIZE, TensorLayout::Nhwc);
    };
    if shape.len() == 4 && shape[3] == 3 {
        let side = u32::try_from(shape[1].max(64)).unwrap_or(DEFAULT_MODEL_INPUT_SIZE);
        (side, TensorLayout::Nhwc)
    } else if shape.len() == 4 && shape[1] == 3 {
        let side = u32::try_from(shape[2].max(64)).unwrap_or(192);
        (side, TensorLayout::Nchw)
    } else {
        (DEFAULT_MODEL_INPUT_SIZE, TensorLayout::Nhwc)
    }
}

impl FaceEstimator for OnnxFaceEstimator {
    fn estimate(&mut self, frame: &RgbFrame) -> Result<Option<RawFaceEstimate>, CamdError> {
        let tensor_data = crop_and_resize_tensor(
            &frame.rgb,
            CropSpec {
                src_w: frame.width,
                src_h: frame.height,
                roi: self.last_roi,
                target_size: self.input_size,
                layout: self.layout,
            },
        );
        let side = usize::try_from(self.input_size).unwrap_or(256);
        let dims = match self.layout {
            TensorLayout::Nchw => [1_usize, 3, side, side],
            TensorLayout::Nhwc => [1_usize, side, side, 3],
        };
        let input = Tensor::from_array((dims, tensor_data))
            .map_err(|e| CamdError::Inference(format!("input tensor: {e}")))?;
        let outputs = self
            .session
            .run(ort::inputs![input])
            .map_err(|e| CamdError::Inference(format!("session run: {e}")))?;
        let spec = DecodeFrameSpec {
            input_size: self.input_size,
            frame_w: frame.width,
            frame_h: frame.height,
            roi: self.last_roi,
            score_activation: self.score_activation,
        };
        let parsed = decode_onnx_outputs(&outputs, spec)?;
        if let Some((estimate, next_roi)) = parsed {
            self.last_roi = next_roi;
            Ok(Some(estimate))
        } else {
            self.last_roi = None;
            Ok(None)
        }
    }
}

#[derive(Clone, Copy)]
struct DecodeFrameSpec {
    input_size: u32,
    frame_w: u32,
    frame_h: u32,
    roi: Option<FaceRoi>,
    score_activation: ScoreActivation,
}

fn decode_onnx_outputs(
    outputs: &SessionOutputs<'_>,
    spec: DecodeFrameSpec,
) -> Result<Option<(RawFaceEstimate, Option<FaceRoi>)>, CamdError> {
    if outputs.len() == 0 {
        return Ok(None);
    }
    let (_, primary) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| CamdError::Inference(format!("extract output[0]: {e}")))?;
    if primary.len() >= 468 * 3 {
        let presence = extract_first_score(outputs, 1).unwrap_or(4.0);
        let side =
            f32::from(u16::try_from(spec.input_size.min(u32::from(u16::MAX))).unwrap_or(256));
        return Ok(decode_mediapipe_landmarks(
            primary,
            LandmarkDecodeCtx {
                presence_score: presence,
                score_activation: spec.score_activation,
                input_size: side,
                frame_w: spec.frame_w,
                frame_h: spec.frame_h,
                roi: spec.roi,
            },
        ));
    }
    let confidence = primary.first().copied().unwrap_or(0.0);
    if !confidence.is_finite() || confidence < 0.2 {
        return Ok(None);
    }
    Ok(Some((
        RawFaceEstimate {
            transform: extract_mat4(outputs, 2),
            blendshapes: extract_blendshapes(outputs, 1),
            confidence,
        },
        None,
    )))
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
    use std::path::Path;

    use super::OnnxFaceEstimator;
    use crate::error::CamdError;

    #[test]
    fn onnx_estimator_reports_actionable_missing_model_error() {
        let missing = OnnxFaceEstimator::load(Path::new("/nonexistent_vstrem_model_dir"));
        assert!(matches!(missing, Err(CamdError::MissingModel { .. })));
    }
}
