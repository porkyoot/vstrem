//! Tracking capture, ONNX inference, and `0o600` preview frame relay backend assembly.

use std::path::Path;

use vstrem_adapters::{CamdFrameRelay, default_cam_relay_socket};

use crate::capture::{FrameSource, SyntheticFrameSource, V4l2FrameSource};
use crate::cli::{CamdArgs, resolve_device_path, resolve_model_dir};
use crate::error::CamdError;
use crate::estimator::{FaceEstimator, OnnxFaceEstimator};
use crate::synthetic::SyntheticFaceEstimator;

pub struct TrackingBackends {
    pub source: Box<dyn FrameSource>,
    pub estimator: Box<dyn FaceEstimator>,
    pub relay: Option<CamdFrameRelay>,
}

fn init_preview_relay(
    args: &CamdArgs,
    dev_path: &Path,
) -> Result<Option<CamdFrameRelay>, CamdError> {
    if let Some(explicit) = args.preview_socket.as_deref() {
        return CamdFrameRelay::bind(explicit)
            .map(Some)
            .map_err(|e| CamdError::Capture(e.to_string()));
    }
    if args.synthetic {
        return Ok(None);
    }
    Ok(CamdFrameRelay::bind(&default_cam_relay_socket(dev_path)).ok())
}

pub fn build_backends(args: &CamdArgs) -> Result<TrackingBackends, CamdError> {
    let dev_path = resolve_device_path(&args.device);
    let relay = init_preview_relay(args, &dev_path)?;
    if args.synthetic {
        return Ok(TrackingBackends {
            source: Box::new(SyntheticFrameSource::new(args.width, args.height)),
            estimator: Box::new(SyntheticFaceEstimator),
            relay,
        });
    }
    let model_dir = resolve_model_dir(args.model_dir.as_deref());
    let estimator = OnnxFaceEstimator::load(&model_dir)?.with_min_confidence(args.min_confidence);
    let source = V4l2FrameSource::open(&dev_path, args.width, args.height)?;
    Ok(TrackingBackends {
        source: Box::new(source),
        estimator: Box::new(estimator),
        relay,
    })
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::build_backends;
    use crate::cli::CamdArgs;
    use crate::error::CamdError;

    #[test]
    fn synthetic_backend_initializes_without_v4l2_or_relay_by_default() -> Result<(), CamdError> {
        let args = CamdArgs::parse_from(["vstrem-camd", "--synthetic"]);
        let mut backends = build_backends(&args)?;
        assert!(backends.relay.is_none());
        let frame = backends.source.next_frame(16)?;
        assert_eq!((frame.width, frame.height), (640, 480));
        Ok(())
    }
}
