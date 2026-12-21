//! Pure ONNX I/O metadata, raw tensor statistics, and continuous face-presence score activation.

use serde::{Deserialize, Serialize};

pub use crate::onnx_landmarks::{
    CoordScale, LandmarkLayout, MIN_LANDMARK_POINTS, NormalizedLandmarks, TensorStats,
    compute_tensor_stats, detect_coord_scale, detect_landmark_layout, normalize_landmark_tensor,
};
use crate::preprocess::TensorLayout;

/// Output activation semantics of the ONNX face-presence head (`Logit` vs `Probability`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScoreKind {
    /// Raw unbounded logit score mapped through a continuous logistic sigmoid (`0.0 -> 0.5`).
    #[default]
    Logit,
    /// Pre-activated probability score in `[0.0, 1.0]`.
    Probability,
}

impl ScoreKind {
    /// Infers [`ScoreKind`] from an ONNX graph output tensor name.
    #[must_use]
    pub fn from_output_name(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();
        if lower.contains("prob") || lower.contains("conf") || lower.contains("sigmoid") {
            Self::Probability
        } else {
            Self::Logit
        }
    }

    /// Evaluates a raw presence scalar into a continuous `[0.0, 1.0]` confidence score.
    #[must_use]
    pub fn eval(self, raw: f32) -> f32 {
        presence_to_confidence(raw, self)
    }
}

/// Converts a raw face-presence scalar to a continuous `[0.0, 1.0]` confidence score.
#[must_use]
pub fn presence_to_confidence(raw: f32, kind: ScoreKind) -> f32 {
    if !raw.is_finite() {
        return 0.0;
    }
    match kind {
        ScoreKind::Logit => 1.0 / (1.0 + (-raw.clamp(-20.0, 20.0)).exp()),
        ScoreKind::Probability => raw.clamp(0.0, 1.0),
    }
}

/// Name and static/dynamic dimensions of a single ONNX model input or output port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TensorPortMeta {
    /// Port tensor name in the ONNX graph.
    pub name: String,
    /// Tensor dimensions (`-1` for dynamic axes).
    pub dims: Vec<i64>,
}

/// Serializable summary of an active estimator's ONNX I/O contract (or `"synthetic"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelIoSummary {
    /// Estimator backend identifier (`"onnx"` or `"synthetic"`).
    pub backend: String,
    /// Square input tensor edge length in pixels.
    pub input_size: u32,
    /// Input tensor channel memory layout (`Nchw` or `Nhwc`).
    pub input_layout: TensorLayout,
    /// Presence-head activation semantics (`Logit` or `Probability`).
    pub score_kind: ScoreKind,
    /// Detected ONNX model input ports.
    pub inputs: Vec<TensorPortMeta>,
    /// Detected ONNX model output ports.
    pub outputs: Vec<TensorPortMeta>,
}

impl ModelIoSummary {
    /// Builds a deterministic summary for the `--synthetic` estimator mode.
    #[must_use]
    pub fn synthetic() -> Self {
        Self {
            backend: "synthetic".to_owned(),
            input_size: 256,
            input_layout: TensorLayout::Nhwc,
            score_kind: ScoreKind::Probability,
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ModelIoSummary, ScoreKind, compute_tensor_stats, presence_to_confidence};

    #[test]
    fn unit_checks_score_kind_and_tensor_stats() {
        assert_eq!(
            ScoreKind::from_output_name("face_prob"),
            ScoreKind::Probability
        );
        assert_eq!(ScoreKind::from_output_name("conv2d_21"), ScoreKind::Logit);
        assert!((presence_to_confidence(0.0, ScoreKind::Logit) - 0.5).abs() < 1e-6);
        assert_eq!(ModelIoSummary::synthetic().backend, "synthetic");
        assert!((compute_tensor_stats(&[2.0, 4.0]).mean - 3.0).abs() < 1e-6);
    }
}
