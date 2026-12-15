//! Library modules for `vstrem-camd` webcam-to-OSC/VMC tracking daemon.

pub mod tracker;

pub use self::tracker::{FacePoseSample, encode_vmc_bundle, synthesize_mock_pose};
