//! Pure 3D `MediaPipe` Face Mesh (468/478 landmarks) -> 6DoF head pose & `ARKit` blendshape decoder.

use glam::{Mat4, Vec3};

use crate::blendshape_solver::solve_blendshapes;
pub use crate::onnx_format::{
    CoordScale, LandmarkLayout, ScoreKind, ScoreKind as ScoreActivation, TensorStats,
    presence_to_confidence,
};
use crate::onnx_format::{MIN_LANDMARK_POINTS, normalize_landmark_tensor};
use crate::pose_solver::solve_rigid_head_pose;
use crate::preprocess::{FaceRoi, SquareCrop, unmap_crop_point_3d};
use crate::roi_tracker::cranial_crop_from_landmarks;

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

/// Full decoded landmark output including pose, next ROI, scale/layout telemetry, and point clouds.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedLandmarkFrame {
    /// Decoded 6DoF head transform, 52 blendshapes, and continuous confidence.
    pub estimate: RawFaceEstimate,
    /// Next-frame padded square crop ROI in source pixels.
    pub next_roi: Option<FaceRoi>,
    /// Auto-detected landmark coordinate scale (`Normalized` vs `Pixels`).
    pub coord_scale: CoordScale,
    /// Auto-detected landmark tensor memory layout (`Interleaved` vs `Planar`).
    pub landmark_layout: LandmarkLayout,
    /// Raw landmark tensor statistics prior to scaling.
    pub raw_stats: TensorStats,
    /// Crop-local normalized `[0.0, 1.0]` landmarks.
    pub local_points: Vec<Vec3>,
    /// Full-frame reprojected normalized `[0.0, 1.0]` landmarks.
    pub frame_points: Vec<Vec3>,
}

/// Context parameters for decoding 3D `MediaPipe` landmarks into full-frame pose & next ROI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandmarkDecodeCtx {
    /// Raw face presence scalar from the model output tensor.
    pub presence_score: f32,
    /// Whether `presence_score` is a raw logit or a pre-activated probability.
    pub score_activation: ScoreKind,
    /// Model input tensor edge size in pixels (e.g. `256.0`).
    pub input_size: f32,
    /// Source camera frame width in pixels.
    pub frame_w: u32,
    /// Source camera frame height in pixels.
    pub frame_h: u32,
    /// Active crop ROI used to produce the input tensor (`None` = full frame letterbox).
    pub roi: Option<FaceRoi>,
}

/// Decodes a `MediaPipe` 468/478 landmark tensor using an explicit [`SquareCrop`] for exact reprojection.
#[must_use]
pub fn decode_mediapipe_landmarks_with_crop(
    coords: &[f32],
    shape: &[i64],
    ctx: LandmarkDecodeCtx,
    crop: SquareCrop,
) -> Option<DecodedLandmarkFrame> {
    let normalized = normalize_landmark_tensor(coords, shape, ctx.input_size)?;
    if normalized.points.len() < MIN_LANDMARK_POINTS {
        return None;
    }
    let frame_points: Vec<Vec3> = normalized
        .points
        .iter()
        .map(|&local| unmap_crop_point_3d(local, crop, ctx.frame_w, ctx.frame_h))
        .collect();

    let transform = solve_rigid_head_pose(&frame_points, ctx.frame_w, ctx.frame_h);
    let blendshapes = solve_blendshapes(&frame_points, ctx.frame_w, ctx.frame_h);
    let next_roi = cranial_crop_from_landmarks(&frame_points, ctx.frame_w, ctx.frame_h)
        .map(|c| c.to_clamped_face_roi(ctx.frame_w, ctx.frame_h));

    Some(DecodedLandmarkFrame {
        estimate: RawFaceEstimate {
            transform,
            blendshapes,
            confidence: presence_to_confidence(ctx.presence_score, ctx.score_activation),
        },
        next_roi,
        coord_scale: normalized.coord_scale,
        landmark_layout: normalized.landmark_layout,
        raw_stats: normalized.raw_stats,
        local_points: normalized.points,
        frame_points,
    })
}

/// Decodes a `MediaPipe` 468/478 landmark tensor using its ONNX `shape` for layout and scale auto-detection.
#[must_use]
pub fn decode_mediapipe_landmarks_with_shape(
    coords: &[f32],
    shape: &[i64],
    ctx: LandmarkDecodeCtx,
) -> Option<DecodedLandmarkFrame> {
    let crop = SquareCrop::resolve(ctx.roi, ctx.frame_w, ctx.frame_h);
    decode_mediapipe_landmarks_with_crop(coords, shape, ctx, crop)
}

/// Extracts a 6DoF head transform, core `ARKit` blendshapes, and next [`FaceRoi`]
/// from `MediaPipe` 468/478 3D face landmarks `(x, y, z)` in `[0..1]` or `[0..input_size]`.
#[must_use]
pub fn decode_mediapipe_landmarks(
    coords: &[f32],
    ctx: LandmarkDecodeCtx,
) -> Option<(RawFaceEstimate, Option<FaceRoi>)> {
    decode_mediapipe_landmarks_with_shape(coords, &[], ctx).map(|d| (d.estimate, d.next_roi))
}

#[cfg(test)]
mod tests {
    use vstrem_core::tracking::blendshape_index;
    use vstrem_domain::ArkitBlendshape;

    use super::{LandmarkDecodeCtx, ScoreKind, decode_mediapipe_landmarks};

    #[test]
    fn decodes_468_landmarks_into_finite_pose_blinks_and_jaw() {
        let mut coords = vec![128.0_f32; 468 * 3];
        coords[33 * 3] = 80.0;
        coords[33 * 3 + 1] = 100.0;
        coords[133 * 3] = 110.0;
        coords[133 * 3 + 1] = 100.0;
        coords[362 * 3] = 146.0;
        coords[362 * 3 + 1] = 100.0;
        coords[263 * 3] = 176.0;
        coords[263 * 3 + 1] = 100.0;
        coords[127 * 3] = 60.0;
        coords[127 * 3 + 1] = 100.0;
        coords[356 * 3] = 196.0;
        coords[356 * 3 + 1] = 100.0;
        coords[10 * 3 + 1] = 50.0;
        coords[151 * 3 + 1] = 70.0;
        coords[168 * 3 + 1] = 95.0;
        coords[6 * 3 + 1] = 105.0;
        coords[195 * 3 + 1] = 115.0;
        coords[2 * 3 + 1] = 130.0;
        coords[152 * 3 + 1] = 210.0;
        coords[13 * 3 + 1] = 155.0;
        coords[14 * 3 + 1] = 185.0;

        let ctx = LandmarkDecodeCtx {
            presence_score: 4.0,
            score_activation: ScoreKind::Logit,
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
    }
}
