//! Face pose & 52 `ARKit` blendshape inference port (`FaceEstimator`) with ONNX Runtime (`ort`)
//! CPU provider (`intra_threads = 2`, ROI tracking, and optional `--dump-debug` telemetry).

use std::path::Path;

use ort::session::Session;
use ort::value::Tensor;

use crate::capture::RgbFrame;
use crate::cli::DEFAULT_MODEL_FILENAME;
use crate::error::CamdError;
use crate::landmarks::RawFaceEstimate;
pub use crate::onnx_decode::DebugInferenceSample;
use crate::onnx_decode::{DecodeFrameSpec, DecodedOnnxOutcome, decode_onnx_outputs};
use crate::onnx_format::ModelIoSummary;
use crate::onnx_session::{build_onnx_input_tensor, inspect_session_io};
use crate::roi_tracker::{DEFAULT_MIN_CONFIDENCE, RoiTracker};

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

    /// Returns static model I/O metadata for `--dump-debug` (`model_io.json`).
    fn model_io(&self) -> ModelIoSummary {
        ModelIoSummary::synthetic()
    }

    /// Enables or disables per-frame debug tensor & landmark capture.
    fn set_debug_capture(&mut self, _enabled: bool) {}

    /// Takes the most recent [`DebugInferenceSample`] captured during [`Self::estimate`].
    fn take_debug_sample(&mut self) -> Option<DebugInferenceSample> {
        None
    }
}

/// CPU ONNX Runtime [`FaceEstimator`] (`ort`, intra-op threads capped to `2`) with ROI tracking.
pub struct OnnxFaceEstimator {
    session: Session,
    model_io: ModelIoSummary,
    roi_tracker: RoiTracker,
    min_confidence: f32,
    capture_debug: bool,
    last_debug: Option<DebugInferenceSample>,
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
        let model_io = inspect_session_io(&session);
        Ok(Self {
            session,
            model_io,
            roi_tracker: RoiTracker::new(),
            min_confidence: DEFAULT_MIN_CONFIDENCE,
            capture_debug: false,
            last_debug: None,
        })
    }

    /// Configures the minimum confidence threshold enforced by the anatomical sanity gate.
    #[must_use]
    pub const fn with_min_confidence(mut self, min_confidence: f32) -> Self {
        self.min_confidence = min_confidence;
        self
    }
}

impl FaceEstimator for OnnxFaceEstimator {
    fn estimate(&mut self, frame: &RgbFrame) -> Result<Option<RawFaceEstimate>, CamdError> {
        let crop = self.roi_tracker.active_crop(frame.width, frame.height);
        let (dims, tensor_data) = build_onnx_input_tensor(frame, crop, &self.model_io);
        let debug_tensor = if self.capture_debug {
            tensor_data.clone()
        } else {
            Vec::new()
        };
        let input = Tensor::from_array((dims, tensor_data))
            .map_err(|e| CamdError::Inference(format!("input tensor: {e}")))?;
        let outputs = self
            .session
            .run(ort::inputs![input])
            .map_err(|e| CamdError::Inference(format!("session run: {e}")))?;
        let spec = DecodeFrameSpec {
            input_size: self.model_io.input_size,
            input_layout: self.model_io.input_layout,
            frame_w: frame.width,
            frame_h: frame.height,
            crop,
            score_kind: self.model_io.score_kind,
            min_confidence: self.min_confidence,
            capture_debug: self.capture_debug,
        };
        let decoded: DecodedOnnxOutcome = decode_onnx_outputs(&outputs, spec, debug_tensor)?;
        if decoded.estimate.is_some() && !decoded.frame_points.is_empty() {
            self.roi_tracker
                .update_from_valid(&decoded.frame_points, frame.width, frame.height);
        } else {
            self.roi_tracker.record_failure();
        }
        self.last_debug = decoded.debug_sample;
        Ok(decoded.estimate)
    }

    fn model_io(&self) -> ModelIoSummary {
        self.model_io.clone()
    }

    fn set_debug_capture(&mut self, enabled: bool) {
        self.capture_debug = enabled;
    }

    fn take_debug_sample(&mut self) -> Option<DebugInferenceSample> {
        self.last_debug.take()
    }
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
