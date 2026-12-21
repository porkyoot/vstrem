//! Typed errors for the `vstrem-camd` webcam capture, ONNX inference, and OSC daemon.

use std::path::PathBuf;

use thiserror::Error;

/// Error returned by `vstrem-camd` capture, inference, model loading, or UDP OSC emission.
#[derive(Debug, Error)]
pub enum CamdError {
    /// Required ONNX model file is missing from the configured model directory.
    #[error(
        "ONNX model not found at `{path}` — run `mise exec -- task fetch-models` to download and verify models into `$XDG_DATA_HOME/vstrem/models`"
    )]
    MissingModel {
        /// Expected ONNX model file path.
        path: PathBuf,
    },
    /// Linux V4L2 camera device could not be opened, configured, or read.
    #[error("V4L2 capture error: {0}")]
    Capture(String),
    /// Frame pixel format decoding (YUYV / MJPEG) failed.
    #[error("frame decode error: {0}")]
    Decode(String),
    /// ONNX Runtime session initialization or inference failed.
    #[error("ONNX Runtime error: {0}")]
    Inference(String),
    /// UDP OSC socket bind, encode, or send failed.
    #[error("OSC transport error: {0}")]
    Osc(String),
    /// `--dump-debug` directory creation, CSV/JSON writing, or PNG encoding failed.
    #[error("debug dump I/O error: {0}")]
    DebugIo(String),
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::CamdError;

    #[test]
    fn missing_model_error_mentions_fetch_models_task() {
        let err = CamdError::MissingModel {
            path: PathBuf::from("/tmp/models/face_landmarker.onnx"),
        };
        let msg = err.to_string();
        assert!(msg.contains("face_landmarker.onnx"));
        assert!(msg.contains("fetch-models"));
    }
}
