//! Deterministic headless [`FaceEstimator`] emitting smooth 6DoF head motion, blinks, and speech.

use glam::{EulerRot, Mat4, Quat, Vec3};
use vstrem_core::tracking::blendshape_index;
use vstrem_domain::ArkitBlendshape;

use crate::capture::RgbFrame;
use crate::error::CamdError;
use crate::estimator::FaceEstimator;
use crate::landmarks::RawFaceEstimate;

/// Deterministic headless [`FaceEstimator`] generating smooth sine-wave 6DoF head motion,
/// periodic natural blinks, and speech (`JawOpen`) from `frame.timestamp_ms`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SyntheticFaceEstimator;

impl FaceEstimator for SyntheticFaceEstimator {
    fn estimate(&mut self, frame: &RgbFrame) -> Result<Option<RawFaceEstimate>, CamdError> {
        let wrapped_ms = u16::try_from(frame.timestamp_ms % 60_000).unwrap_or(0);
        let t = f32::from(wrapped_ms) * 0.001;
        let rot = Quat::from_euler(
            EulerRot::YXZ,
            (t * 0.9).sin() * 0.32,
            (t * 0.6).cos() * 0.16,
            (t * 0.4).sin() * 0.08,
        )
        .normalize();
        let pos = Vec3::new((t * 0.5).sin() * 0.04, (t * 0.7).cos() * 0.02, 0.0);

        let blink_mod = (t % 3.2) - 3.04;
        let blink = if blink_mod > 0.0 {
            ((blink_mod / 0.16) * core::f32::consts::PI)
                .sin()
                .clamp(0.0, 1.0)
        } else {
            0.0
        };
        let jaw = f32::mul_add((t * 2.4).sin(), 0.5, 0.5).clamp(0.0, 1.0) * 0.45;
        let smile = f32::mul_add((t * 0.7).sin(), 0.5, 0.5).clamp(0.0, 1.0) * 0.35;

        let mut blendshapes = [0.0_f32; 52];
        blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] = blink;
        blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkRight)] = blink;
        blendshapes[blendshape_index(ArkitBlendshape::JawOpen)] = jaw;
        blendshapes[blendshape_index(ArkitBlendshape::MouthSmileLeft)] = smile;
        blendshapes[blendshape_index(ArkitBlendshape::MouthSmileRight)] = smile;

        Ok(Some(RawFaceEstimate {
            transform: Mat4::from_rotation_translation(rot, pos),
            blendshapes,
            confidence: 0.98,
        }))
    }
}

#[cfg(test)]
mod tests {
    use vstrem_core::tracking::blendshape_index;
    use vstrem_domain::ArkitBlendshape;

    use super::SyntheticFaceEstimator;
    use crate::capture::{FrameSource, SyntheticFrameSource};
    use crate::error::CamdError;
    use crate::estimator::FaceEstimator;

    #[test]
    fn synthetic_estimator_emits_finite_pose_and_periodic_blink() -> Result<(), CamdError> {
        let mut src = SyntheticFrameSource::new(32, 24);
        let mut est = SyntheticFaceEstimator;
        let frame = src.next_frame(3_120)?;
        let out = est.estimate(&frame)?;
        assert!(out.is_some());
        if let Some(raw) = out {
            assert!(raw.transform.is_finite());
            assert!(raw.blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] > 0.5);
            assert!(raw.confidence > 0.9);
        }
        Ok(())
    }
}
