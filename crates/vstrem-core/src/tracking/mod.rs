//! Pure synchronous face-tracking pipeline: 6DoF pose conversion, 1€ filtering,
//! neutral calibration, 52 `ARKit` blendshape mapping, and eye-gaze extraction.

pub mod blendshapes;
pub mod one_euro;
pub mod one_euro_quat;
pub mod pose;

use glam::{Mat4, Quat, Vec3};
use vstrem_domain::{CalibrationOffset, UnitFloat};

pub use self::blendshapes::{
    BlendshapeCurve, EyeGazePose, TrackedFaceFrame, blendshape_index, extract_eye_gaze,
    map_blendshapes,
};
pub use self::one_euro::{OneEuroParams, OneEuroScalar, OneEuroVec3};
pub use self::one_euro_quat::OneEuroQuat;
pub use self::pose::{
    HeadNeckPose, PoseConfig, extract_pose_from_matrix, extract_unclamped_pose,
    split_head_neck_rotation,
};

const DEFAULT_MAX_EYE_GAZE_RAD: f32 = 0.35;

/// Stateful, 100% pure synchronous face-tracking filter and calibration pipeline.
#[derive(Debug, Clone)]
pub struct TrackingPipeline {
    pose_config: PoseConfig,
    curve: BlendshapeCurve,
    calibration: CalibrationOffset,
    last_raw_rot: Quat,
    last_raw_pos: Vec3,
    pos_filter: OneEuroVec3,
    rot_filter: OneEuroQuat,
    blend_filters: [OneEuroScalar; 52],
}

impl TrackingPipeline {
    /// Creates a new [`TrackingPipeline`] with explicit pose, 1€ filter, and blendshape settings.
    #[must_use]
    pub const fn new(
        pose_config: PoseConfig,
        filter_params: OneEuroParams,
        curve: BlendshapeCurve,
    ) -> Self {
        Self {
            pose_config,
            curve,
            calibration: CalibrationOffset {
                inv_rotation: Quat::IDENTITY,
                ref_position: Vec3::ZERO,
            },
            last_raw_rot: Quat::IDENTITY,
            last_raw_pos: Vec3::ZERO,
            pos_filter: OneEuroVec3::new(filter_params),
            rot_filter: OneEuroQuat::new(filter_params),
            blend_filters: [OneEuroScalar::new(filter_params); 52],
        }
    }

    /// Captures the latest raw head pose as the new neutral calibration reference.
    pub fn recalibrate(&mut self) {
        self.calibration = CalibrationOffset::capture(self.last_raw_rot, self.last_raw_pos);
    }

    /// Returns the active [`CalibrationOffset`].
    #[must_use]
    pub const fn calibration(&self) -> CalibrationOffset {
        self.calibration
    }

    /// Processes a raw 4x4 facial transform matrix and 52 `ARKit` scores at timestamp `now_ms`.
    ///
    /// Returns `None` if `raw_matrix` is non-finite or degenerate.
    pub fn process_raw(
        &mut self,
        raw_matrix: Mat4,
        raw_scores: &[f32; 52],
        confidence: f32,
        now_ms: u64,
    ) -> Option<TrackedFaceFrame> {
        let (raw_rot, raw_pos) = extract_unclamped_pose(raw_matrix, self.pose_config.mirror_x)?;
        self.last_raw_rot = raw_rot;
        self.last_raw_pos = raw_pos;

        let cal_rot = self.calibration.apply_rotation(raw_rot);
        let cal_pos = self.calibration.apply_position(raw_pos);
        let max_t = self.pose_config.max_translation_m.max(0.0);
        let clamped_pos = cal_pos.clamp(Vec3::splat(-max_t), Vec3::splat(max_t));

        let filtered_rot = self.rot_filter.filter(cal_rot, now_ms);
        let filtered_pos = self.pos_filter.filter(clamped_pos, now_ms);
        let (head_rotation, neck_rotation) = split_head_neck_rotation(
            filtered_rot,
            &PoseConfig {
                mirror_x: false,
                ..self.pose_config
            },
        );

        let mapped = map_blendshapes(raw_scores, &self.curve);
        let mut blendshapes = [UnitFloat::ZERO; 52];
        for (idx, weight) in mapped.iter().enumerate() {
            let smoothed = self.blend_filters[idx].filter(weight.get(), now_ms);
            blendshapes[idx] = UnitFloat::clamped(smoothed);
        }
        let gaze = extract_eye_gaze(&blendshapes, DEFAULT_MAX_EYE_GAZE_RAD);
        let conf = if confidence.is_finite() {
            UnitFloat::clamped(confidence)
        } else {
            UnitFloat::ZERO
        };

        Some(TrackedFaceFrame {
            timestamp_ms: now_ms,
            head_position: filtered_pos,
            head_rotation,
            neck_rotation,
            left_eye_rotation: gaze.left_eye,
            right_eye_rotation: gaze.right_eye,
            blendshapes,
            confidence: conf,
        })
    }
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Quat, Vec3};
    use vstrem_domain::{ArkitBlendshape, UnitFloat};

    use super::{BlendshapeCurve, OneEuroParams, PoseConfig, TrackingPipeline, blendshape_index};

    #[test]
    fn pipeline_recalibrates_off_center_pose_to_identity_and_filters_blendshapes() {
        let mut pipe = TrackingPipeline::new(
            PoseConfig::default(),
            OneEuroParams::new(2.0, 0.05, 1.0),
            BlendshapeCurve::default(),
        );
        let raw_mat =
            Mat4::from_rotation_translation(Quat::from_rotation_y(0.4), Vec3::new(0.15, 0.05, 0.0));
        let mut scores = [0.0_f32; 52];
        scores[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] = 0.85;

        let first_opt = pipe.process_raw(raw_mat, &scores, 0.92, 100);
        assert!(first_opt.is_some());
        let Some(first) = first_opt else {
            return;
        };
        let (yaw_first, _, _) = first.head_rotation.to_euler(glam::EulerRot::YXZ);
        assert!(yaw_first < -0.2);
        assert!(first.blendshape(ArkitBlendshape::EyeBlinkLeft).get() > 0.8);
        assert!((first.confidence.get() - 0.92).abs() < 1e-5);

        pipe.recalibrate();
        assert!(pipe.calibration().inv_rotation.dot(Quat::IDENTITY).abs() < 0.998);

        let mut latest = first;
        for step in 1..=20_u64 {
            let next = pipe.process_raw(raw_mat, &scores, f32::NAN, 100 + step * 33);
            assert!(next.is_some());
            if let Some(frame) = next {
                latest = frame;
            }
        }
        assert!(latest.head_rotation.dot(Quat::IDENTITY).abs() > 0.999);
        assert!(latest.head_position.length() < 0.02);
        assert_eq!(latest.confidence, UnitFloat::ZERO);
        assert!(pipe.process_raw(Mat4::ZERO, &scores, 1.0, 999).is_none());
    }
}
