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

/// Context parameters for decoding 3D `MediaPipe` landmarks into pose & ROI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandmarkDecodeCtx {
    /// Raw face presence logit or probability.
    pub presence_score: f32,
    /// Model input tensor edge size in pixels (e.g. `256.0`).
    pub input_size: f32,
    /// Source camera frame width in pixels.
    pub frame_w: u32,
    /// Source camera frame height in pixels.
    pub frame_h: u32,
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
        .map(|c| Vec3::new(c[0] / scale, c[1] / scale, c[2] / scale))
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
            confidence: sigmoid(ctx.presence_score),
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

fn sigmoid(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    if (0.0..=1.0).contains(&x) {
        return x;
    }
    1.0 / (1.0 + (-x.clamp(-20.0, 20.0)).exp())
}

#[cfg(test)]
mod tests {
    use vstrem_core::tracking::blendshape_index;
    use vstrem_domain::ArkitBlendshape;

    use super::{LandmarkDecodeCtx, decode_mediapipe_landmarks};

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
            input_size: 256.0,
            frame_w: 640,
            frame_h: 480,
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
    }
}
