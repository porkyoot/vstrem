//! RGB8 thumbnail downsampling and `CamdDebugFrame` encoder for `CamdDebugServer`.

use glam::{EulerRot, Mat4, Quat};
use vstrem_core::tracking::TrackedFaceFrame;
use vstrem_domain::ArkitBlendshape;
use vstrem_ipc::{CamdDebugFrame, CamdDebugMeta, encode_camd_debug_frame};
use vstrem_tokens::f32_to_u32_round_clamped;

use crate::capture::RgbFrame;
use crate::estimator::DebugInferenceSample;
use crate::landmarks::RawFaceEstimate;
use crate::preprocess::{FaceRoi, u32_to_f32};
use crate::synthetic_debug_mesh::{
    build_synthetic_face_landmarks, build_synthetic_test_pattern_rgb,
};

const DEBUG_THUMB_MAX_W: u32 = 320;

struct RgbThumb {
    width: u32,
    height: u32,
    rgb: Vec<u8>,
}

/// Inputs required to assemble and encode a single `CamdDebugFrame`.
pub struct DebugPublishInput<'a> {
    /// Monotonic frame sequence number.
    pub seq: u64,
    /// Capture duration in milliseconds.
    pub capture_ms: f32,
    /// Inference duration in milliseconds.
    pub infer_ms: f32,
    /// Consecutive hold/rejected frames.
    pub hold_frames: u32,
    /// Horizontal mirroring flag.
    pub mirror_x: bool,
    /// Whether `vstrem-camd` is running in `--synthetic` mode.
    pub synthetic: bool,
    /// Captured source `RGB8` frame.
    pub frame: &'a RgbFrame,
    /// Raw unfiltered estimator output (`None` if rejected/missing).
    pub raw: Option<&'a RawFaceEstimate>,
    /// Filtered `TrackingPipeline` output.
    pub tracked: Option<&'a TrackedFaceFrame>,
    /// Optional ONNX debug sample containing `frame_points` and `roi_used`.
    pub sample: Option<&'a DebugInferenceSample>,
}

fn downsample_rgb8(src_w: u32, src_h: u32, src_rgb: &[u8], max_w: u32) -> RgbThumb {
    if src_w == 0 || src_h == 0 || max_w == 0 {
        return RgbThumb {
            width: 1,
            height: 1,
            rgb: vec![0, 0, 0],
        };
    }
    let dst_w = src_w.clamp(1, max_w);
    let dst_h = ((u64::from(src_h) * u64::from(dst_w)) / u64::from(src_w))
        .clamp(1, u64::from(max_w))
        .try_into()
        .unwrap_or(1);
    let sw = usize::try_from(src_w).unwrap_or(1);
    let sh = usize::try_from(src_h).unwrap_or(1);
    let dw = usize::try_from(dst_w).unwrap_or(1);
    let dh = usize::try_from(dst_h).unwrap_or(1);
    let mut rgb = vec![0_u8; dw.saturating_mul(dh).saturating_mul(3)];
    if src_rgb.len() < sw.saturating_mul(sh).saturating_mul(3) {
        return RgbThumb {
            width: dst_w,
            height: dst_h,
            rgb,
        };
    }
    for y in 0..dh {
        let sy = (y * sh) / dh;
        for x in 0..dw {
            let sx = (x * sw) / dw;
            let s_idx = (sy * sw + sx) * 3;
            let d_idx = (y * dw + x) * 3;
            rgb[d_idx..d_idx + 3].copy_from_slice(&src_rgb[s_idx..s_idx + 3]);
        }
    }
    RgbThumb {
        width: dst_w,
        height: dst_h,
        rgb,
    }
}

fn quat_euler_deg(q: Quat) -> [f32; 3] {
    let euler = glam::Vec3::from(q.normalize().to_euler(EulerRot::YXZ));
    [
        euler.x.to_degrees(),
        euler.y.to_degrees(),
        euler.z.to_degrees(),
    ]
}

fn mat4_euler_deg(m: Mat4) -> [f32; 3] {
    quat_euler_deg(Quat::from_mat4(&m))
}

fn roi_to_norm(roi: FaceRoi, frame_w: u32, frame_h: u32) -> [f32; 4] {
    let fw = u32_to_f32(frame_w).max(1.0);
    let fh = u32_to_f32(frame_h).max(1.0);
    [
        (u32_to_f32(roi.x) / fw).clamp(0.0, 1.0),
        (u32_to_f32(roi.y) / fh).clamp(0.0, 1.0),
        (u32_to_f32(roi.width) / fw).clamp(0.0, 1.0),
        (u32_to_f32(roi.height) / fh).clamp(0.0, 1.0),
    ]
}

fn build_thumb(input: &DebugPublishInput<'_>) -> RgbThumb {
    if input.synthetic {
        let width = input.frame.width.clamp(1, DEBUG_THUMB_MAX_W);
        let aspect_h = u32_to_f32(width) * u32_to_f32(input.frame.height)
            / u32_to_f32(input.frame.width).max(1.0);
        let height = f32_to_u32_round_clamped(aspect_h, DEBUG_THUMB_MAX_W).max(1);
        let rgb = build_synthetic_test_pattern_rgb(width, height, input.frame.timestamp_ms);
        return RgbThumb { width, height, rgb };
    }
    downsample_rgb8(
        input.frame.width,
        input.frame.height,
        &input.frame.rgb,
        DEBUG_THUMB_MAX_W,
    )
}

fn extract_landmarks(
    input: &DebugPublishInput<'_>,
    raw_euler_deg: [f32; 3],
    jaw_open: f32,
    blink_lr: [f32; 2],
) -> Vec<[f32; 2]> {
    if let Some(s) = input.sample
        && !s.frame_points.is_empty()
    {
        return s.frame_points.iter().map(|p| [p.x, p.y]).collect();
    }
    if input.synthetic {
        return build_synthetic_face_landmarks(raw_euler_deg, jaw_open, blink_lr);
    }
    Vec::new()
}

/// Assembles and encodes a [`CamdDebugFrame`] for connected debug subscribers.
#[must_use]
pub fn build_and_encode_debug_frame(input: &DebugPublishInput<'_>) -> Option<Vec<u8>> {
    let raw_euler_deg = input.raw.map_or([0.0; 3], |r| mat4_euler_deg(r.transform));
    let filtered_euler_deg = input
        .tracked
        .map_or(raw_euler_deg, |t| quat_euler_deg(t.head_rotation));
    let jaw_open = input
        .tracked
        .map_or(0.0, |t| t.blendshape(ArkitBlendshape::JawOpen).get());
    let blink_lr = input.tracked.map_or([0.0, 0.0], |t| {
        [
            t.blendshape(ArkitBlendshape::EyeBlinkLeft).get(),
            t.blendshape(ArkitBlendshape::EyeBlinkRight).get(),
        ]
    });
    let thumb = build_thumb(input);
    let landmarks_norm = extract_landmarks(input, raw_euler_deg, jaw_open, blink_lr);
    let roi_norm = input
        .sample
        .and_then(|s| s.roi_used.or(s.next_roi))
        .map_or([0.28, 0.16, 0.44, 0.64], |r| {
            roi_to_norm(r, input.frame.width, input.frame.height)
        });
    let meta = CamdDebugMeta {
        seq: input.seq,
        frame_w: input.frame.width,
        frame_h: input.frame.height,
        thumb_w: thumb.width,
        thumb_h: thumb.height,
        confidence: input.raw.map_or(0.0, |r| r.confidence),
        face_tracked: input.raw.is_some(),
        hold_frames: input.hold_frames,
        capture_ms: input.capture_ms,
        infer_ms: input.infer_ms,
        roi_norm,
        raw_euler_deg,
        filtered_euler_deg,
        jaw_open,
        blink_lr,
        mirror_x: input.mirror_x,
    };
    encode_camd_debug_frame(&CamdDebugFrame {
        meta,
        landmarks_norm,
        rgb_thumb: thumb.rgb,
    })
    .ok()
}

#[cfg(test)]
mod tests {
    use super::{DEBUG_THUMB_MAX_W, downsample_rgb8};

    #[test]
    fn downsamples_rgb8_preserving_aspect_ratio() {
        let src = vec![200_u8; 640 * 480 * 3];
        let thumb = downsample_rgb8(640, 480, &src, DEBUG_THUMB_MAX_W);
        assert_eq!((thumb.width, thumb.height), (320, 240));
        assert_eq!(thumb.rgb.len(), 320 * 240 * 3);
    }
}
