//! Library modules for `vstrem-camd` low-latency CPU webcam-to-OSC/VMC tracking daemon.

mod backends;
pub mod capture;
pub mod cli;
pub mod error;
pub mod estimator;
pub mod landmarks;
pub mod preprocess;
pub mod runner;
pub mod synthetic;

pub use self::capture::{FrameSource, RgbFrame, SyntheticFrameSource, V4l2FrameSource};
pub use self::cli::{CamdArgs, DEFAULT_MODEL_FILENAME, resolve_device_path, resolve_model_dir};
pub use self::error::CamdError;
pub use self::estimator::{FaceEstimator, OnnxFaceEstimator};
pub use self::landmarks::{LandmarkDecodeCtx, RawFaceEstimate, decode_mediapipe_landmarks};
pub use self::preprocess::{
    CropSpec, FaceRoi, TensorLayout, crop_and_resize_tensor, roi_from_landmarks,
};
pub use self::runner::{CamdRunStats, run_camd};
pub use self::synthetic::SyntheticFaceEstimator;
