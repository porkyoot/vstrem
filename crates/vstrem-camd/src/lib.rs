//! Library modules for `vstrem-camd` low-latency CPU webcam-to-OSC/VMC tracking daemon.

mod backends;
pub mod blendshape_solver;
pub mod capture;
pub mod cli;
pub mod debug_frame_builder;
pub mod debug_probe;
pub mod debug_render;
pub mod debug_server;
mod debug_snapshot;
pub mod error;
pub mod estimator;
pub mod landmarks;
mod onnx_decode;
pub mod onnx_format;
mod onnx_landmarks;
mod onnx_session;
pub mod pose_solver;
pub mod preprocess;
pub mod preprocess_bilinear;
pub mod roi_tracker;
pub mod runner;
mod runner_step;
pub mod synthetic;
pub mod synthetic_debug_mesh;

pub use self::blendshape_solver::solve_blendshapes;
pub use self::capture::{FrameSource, RgbFrame, SyntheticFrameSource, V4l2FrameSource};
pub use self::cli::{
    CamdArgs, DEFAULT_MODEL_FILENAME, DebugSocketArgs, resolve_device_path, resolve_model_dir,
};
pub use self::debug_server::CamdDebugServer;
pub use self::error::CamdError;
pub use self::estimator::{DebugInferenceSample, FaceEstimator, OnnxFaceEstimator};
pub use self::landmarks::{
    DecodedLandmarkFrame, LandmarkDecodeCtx, RawFaceEstimate, decode_mediapipe_landmarks,
    decode_mediapipe_landmarks_with_crop, decode_mediapipe_landmarks_with_shape,
};
pub use self::onnx_format::{
    CoordScale, LandmarkLayout, ModelIoSummary, NormalizedLandmarks, ScoreKind, TensorPortMeta,
    TensorStats, compute_tensor_stats, detect_coord_scale, detect_landmark_layout,
    normalize_landmark_tensor, presence_to_confidence,
};
pub use self::pose_solver::{solve_cranial_rotation, solve_rigid_head_pose};
pub use self::preprocess::{
    CropSpec, FaceRoi, SquareCrop, TensorLayout, map_frame_point, roi_from_landmarks,
    unmap_crop_point, unmap_crop_point_3d,
};
pub use self::preprocess_bilinear::{crop_and_resize_bilinear, crop_and_resize_tensor};
pub use self::roi_tracker::{
    DEFAULT_MIN_CONFIDENCE, RoiTracker, cranial_crop_from_landmarks, is_anatomically_valid,
};
pub use self::runner::{CamdRunStats, run_camd};
pub use self::synthetic::SyntheticFaceEstimator;
