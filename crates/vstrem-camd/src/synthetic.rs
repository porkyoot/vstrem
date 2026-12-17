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
        let hi = u32::try_from(frame.timestamp_ms >> 32).unwrap_or(u32::MAX);
        let lo = u32::try_from(frame.timestamp_ms & 0xFFFF_FFFF).unwrap_or(0);
        let seconds_f64 = f64::from(hi).mul_add(4_294_967_296.0, f64::from(lo)) * 0.001;
        let phase = |freq: f64| {
            vstrem_tokens::f64_to_f32((seconds_f64 * freq).rem_euclid(std::f64::consts::TAU))
        };
        let rot = Quat::from_euler(
            EulerRot::YXZ,
            phase(0.9).sin() * 0.32,
            phase(0.6).cos() * 0.16,
            phase(0.4).sin() * 0.08,
        )
        .normalize();
        let pos = Vec3::new(phase(0.5).sin() * 0.04, phase(0.7).cos() * 0.02, 0.0);

        let blink_mod = vstrem_tokens::f64_to_f32(seconds_f64.rem_euclid(3.2)) - 3.04;
        let blink = if blink_mod > 0.0 {
            ((blink_mod / 0.16) * core::f32::consts::PI)
                .sin()
                .clamp(0.0, 1.0)
        } else {
            0.0
        };
        let jaw = f32::mul_add(phase(2.4).sin(), 0.5, 0.5).clamp(0.0, 1.0) * 0.45;
        let smile = f32::mul_add(phase(0.7).sin(), 0.5, 0.5).clamp(0.0, 1.0) * 0.35;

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

        let f_before = src.next_frame(59_990)?;
        let f_after = src.next_frame(60_010)?;
        let est_before = est.estimate(&f_before)?;
        let est_after = est.estimate(&f_after)?;
        assert!(est_before.is_some() && est_after.is_some());
        if let (Some(b), Some(a)) = (est_before, est_after) {
            let rot_before = b.transform.to_scale_rotation_translation().1;
            let rot_after = a.transform.to_scale_rotation_translation().1;
            assert!(rot_before.dot(rot_after).abs() > 0.999);
        }
        Ok(())
    }
}
