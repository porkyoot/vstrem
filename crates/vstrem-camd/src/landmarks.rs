//! Pure 3D `MediaPipe` Face Mesh (468/478 landmarks) -> 6DoF head pose & `ARKit` blendshape decoder.

use glam::{EulerRot, Mat4, Quat, Vec3};
use vstrem_core::tracking::blendshape_index;
use vstrem_domain::ArkitBlendshape;

use crate::preprocess::{FaceRoi, roi_from_landmarks};

const MIN_LANDMARKS: usize = 468;

/// Raw model output before 1€ filtering, calibration, and coordinate clamping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawFaceEstimate {
    /// Camera-space 4x4 facial transformation matrix.
    pub transform: Mat4,
    /// Raw 52 `ARKit` blendshape scores.
    pub blendshapes: [f32; 52],
    /// Face detection / landmark confidence in `[0.0, 1.0]`.
    pub confidence: f32,
}

/// Output activation semantics of the ONNX face-presence head (`Logit` vs `Probability`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScoreActivation {
    /// Raw unbounded logit score mapped through a smooth logistic sigmoid (`0.0 -> 0.5`).
    #[default]
    Logit,
    /// Pre-activated probability score in `[0.0, 1.0]`.
    Probability,
}

impl ScoreActivation {
    /// Infers [`ScoreActivation`] from an ONNX graph output tensor name.
    #[must_use]
    pub fn from_output_name(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();
        if lower.contains("prob") || lower.contains("conf") {
            Self::Probability
        } else {
            Self::Logit
        }
    }

    /// Maps a raw scalar model output into a continuous `[0.0, 1.0]` confidence score.
    #[must_use]
    pub fn eval(self, raw: f32) -> f32 {
        if !raw.is_finite() {
            return 0.0;
        }
        match self {
            Self::Logit => 1.0 / (1.0 + (-raw.clamp(-20.0, 20.0)).exp()),
            Self::Probability => raw.clamp(0.0, 1.0),
        }
    }
}

/// Context parameters for decoding 3D `MediaPipe` landmarks into full-frame pose & next ROI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandmarkDecodeCtx {
    /// Raw face presence scalar from the model output tensor.
    pub presence_score: f32,
    /// Whether `presence_score` is a raw logit or a pre-activated probability.
    pub score_activation: ScoreActivation,
    /// Model input tensor edge size in pixels (e.g. `256.0`).
    pub input_size: f32,
    /// Source camera frame width in pixels.
    pub frame_w: u32,
    /// Source camera frame height in pixels.
    pub frame_h: u32,
    /// Active crop ROI used to produce the input tensor (`None` = full frame).
    pub roi: Option<FaceRoi>,
}

fn u32_px_to_f32(px: u32) -> f32 {
    f32::from(u16::try_from(px.min(u32::from(u16::MAX))).unwrap_or(u16::MAX))
}

fn reproject_crop_point(local_norm: Vec3, ctx: &LandmarkDecodeCtx) -> Vec3 {
    let Some(roi) = ctx.roi else {
        return local_norm;
    };
    if ctx.frame_w == 0 || ctx.frame_h == 0 {
        return local_norm;
    }
    let fw = u32_px_to_f32(ctx.frame_w).max(1.0);
    let fh = u32_px_to_f32(ctx.frame_h).max(1.0);
    let rw = u32_px_to_f32(roi.width);
    let rh = u32_px_to_f32(roi.height);
    Vec3::new(
        local_norm.x.mul_add(rw, u32_px_to_f32(roi.x)) / fw,
        local_norm.y.mul_add(rh, u32_px_to_f32(roi.y)) / fh,
        local_norm.z * (rw / fw),
    )
}

/// Extracts a 6DoF head transform, core `ARKit` blendshapes, and next [`FaceRoi`]
/// from `MediaPipe` 468/478 3D face landmarks `(x, y, z)` in `0..input_size` coordinates.
#[must_use]
pub fn decode_mediapipe_landmarks(
    coords: &[f32],
    ctx: LandmarkDecodeCtx,
) -> Option<(RawFaceEstimate, Option<FaceRoi>)> {
    let scale = ctx.input_size.max(1.0);
    let points: Vec<Vec3> = coords
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| {
            let local = Vec3::new(c[0] / scale, c[1] / scale, c[2] / scale);
            reproject_crop_point(local, &ctx)
        })
        .collect();
    if points.len() < MIN_LANDMARKS {
        return None;
    }

    let left_eye = points[33];
    let right_eye = points[263];
    let nose = points[1];
    let eye_vec = right_eye - left_eye;
    let eye_mid = left_eye.midpoint(right_eye);
    let face_height = (points[152] - points[10]).length().max(1e-4);
    let eye_span = eye_vec.length().max(1e-4);

    let roll = eye_vec.y.atan2(eye_vec.x);
    let yaw = ((nose.x - eye_mid.x) / eye_span) * 1.6;
    let pitch = (((nose.y - eye_mid.y) / face_height) - 0.18) * 1.8;
    let rot = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll).normalize();
    let pos = Vec3::new((nose.x - 0.5) * 0.4, (0.5 - nose.y) * 0.4, -nose.z * 0.4);

    let blendshapes = compute_landmark_blendshapes(&points, eye_span, face_height);
    let norm_pairs: Vec<(f32, f32)> = points.iter().map(|p| (p.x, p.y)).collect();
    let next_roi = roi_from_landmarks(&norm_pairs, ctx.frame_w, ctx.frame_h);

    Some((
        RawFaceEstimate {
            transform: Mat4::from_rotation_translation(rot, pos),
            blendshapes,
            confidence: ctx.score_activation.eval(ctx.presence_score),
        },
        next_roi,
    ))
}

fn compute_landmark_blendshapes(points: &[Vec3], eye_span: f32, face_height: f32) -> [f32; 52] {
    let mut blendshapes = [0.0_f32; 52];
    let left_open = (points[159].y - points[145].y).abs() / eye_span;
    let right_open = (points[386].y - points[374].y).abs() / eye_span;
    blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] =
        (1.0 - (left_open / 0.11)).clamp(0.0, 1.0);
    blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkRight)] =
        (1.0 - (right_open / 0.11)).clamp(0.0, 1.0);

    let mouth_open = (points[14].y - points[13].y).abs() / face_height;
    blendshapes[blendshape_index(ArkitBlendshape::JawOpen)] =
        ((mouth_open - 0.02) / 0.18).clamp(0.0, 1.0);

    let mouth_width = (points[291] - points[61]).length() / eye_span;
    let smile = ((mouth_width - 0.65) / 0.25).clamp(0.0, 1.0);
    blendshapes[blendshape_index(ArkitBlendshape::MouthSmileLeft)] = smile;
    blendshapes[blendshape_index(ArkitBlendshape::MouthSmileRight)] = smile;
    blendshapes
}

#[cfg(test)]
mod tests {
    use vstrem_core::tracking::blendshape_index;
    use vstrem_domain::ArkitBlendshape;

    use super::{LandmarkDecodeCtx, ScoreActivation, decode_mediapipe_landmarks};

    #[test]
    fn decodes_468_landmarks_into_finite_pose_blinks_and_jaw() {
        let mut coords = vec![128.0_f32; 468 * 3];
        coords[33 * 3] = 80.0;
        coords[33 * 3 + 1] = 100.0;
        coords[263 * 3] = 176.0;
        coords[263 * 3 + 1] = 100.0;
        coords[10 * 3 + 1] = 50.0;
        coords[152 * 3 + 1] = 210.0;
        coords[3] = 128.0;
        coords[4] = 128.0;
        coords[13 * 3 + 1] = 155.0;
        coords[14 * 3 + 1] = 185.0;

        let ctx = LandmarkDecodeCtx {
            presence_score: 4.0,
            score_activation: ScoreActivation::Logit,
            input_size: 256.0,
            frame_w: 640,
            frame_h: 480,
            roi: None,
        };
        let res = decode_mediapipe_landmarks(&coords, ctx);
        assert!(res.is_some());
        if let Some((est, roi)) = res {
            assert!(est.transform.is_finite());
            assert!(est.confidence > 0.9);
            assert!(est.blendshapes[blendshape_index(ArkitBlendshape::JawOpen)] > 0.5);
            assert!(roi.is_some());
        }
        assert!(decode_mediapipe_landmarks(&[0.0; 12], ctx).is_none());
        assert_eq!(
            ScoreActivation::from_output_name("face_probability"),
            ScoreActivation::Probability
        );
        assert_eq!(
            ScoreActivation::from_output_name("conv2d_21"),
            ScoreActivation::Logit
        );
    }
}
