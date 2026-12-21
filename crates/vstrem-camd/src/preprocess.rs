//! Pure CPU frame preprocessing types, isotropic `SquareCrop` letterbox mapping, and ROI helper.

use glam::Vec3;
use serde::{Deserialize, Serialize};
use vstrem_tokens::{f32_to_u32_round_clamped, f64_to_f32};

/// Rectangular face Region of Interest (ROI) in source frame pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceRoi {
    /// Left X offset in pixels.
    pub x: u32,
    /// Top Y offset in pixels.
    pub y: u32,
    /// ROI width in pixels (`>= 1`).
    pub width: u32,
    /// ROI height in pixels (`>= 1`).
    pub height: u32,
}

/// Tensor memory layout expected by an ONNX vision model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TensorLayout {
    /// Channels-first `[1, 3, H, W]`.
    Nchw,
    /// Channels-last `[1, H, W, 3]` (`MediaPipe` / `TFLite`-converted ONNX models).
    Nhwc,
}

/// Parameter object specifying crop ROI, source dimensions, target square size, and tensor layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CropSpec {
    /// Source frame width in pixels.
    pub src_w: u32,
    /// Source frame height in pixels.
    pub src_h: u32,
    /// Optional face ROI (`None` uses a centered enclosing square letterbox).
    pub roi: Option<FaceRoi>,
    /// Target square tensor edge length in pixels (e.g. `192` or `256`).
    pub target_size: u32,
    /// Output tensor channel layout (`Nchw` or `Nhwc`).
    pub layout: TensorLayout,
}

/// Continuous square crop window in source pixel coordinates (`x`/`y` may be negative for letterboxing).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SquareCrop {
    /// Left X offset in source pixels (negative when padded on the left).
    pub x: f32,
    /// Top Y offset in source pixels (negative when padded on the top).
    pub y: f32,
    /// Square edge length in source pixels (`> 0.0`).
    pub side_px: f32,
}

impl SquareCrop {
    /// Builds a centered enclosing square letterbox covering 100% of a `frame_w x frame_h` image.
    #[must_use]
    pub fn enclosing_letterbox(frame_w: u32, frame_h: u32) -> Self {
        let fw = u32_to_f32(frame_w).max(1.0);
        let fh = u32_to_f32(frame_h).max(1.0);
        let side_px = fw.max(fh);
        Self {
            x: (fw - side_px) * 0.5,
            y: (fh - side_px) * 0.5,
            side_px,
        }
    }

    /// Converts an integer [`FaceRoi`] into a centered isotropic [`SquareCrop`].
    #[must_use]
    pub fn from_face_roi(roi: FaceRoi) -> Self {
        let w = u32_to_f32(roi.width.max(1));
        let h = u32_to_f32(roi.height.max(1));
        let side_px = w.max(h);
        let cx = w.mul_add(0.5, u32_to_f32(roi.x));
        let cy = h.mul_add(0.5, u32_to_f32(roi.y));
        Self {
            x: side_px.mul_add(-0.5, cx),
            y: side_px.mul_add(-0.5, cy),
            side_px,
        }
    }

    /// Resolves a [`SquareCrop`] from an optional [`FaceRoi`] and source dimensions.
    #[must_use]
    pub fn resolve(roi: Option<FaceRoi>, frame_w: u32, frame_h: u32) -> Self {
        roi.map_or_else(
            || Self::enclosing_letterbox(frame_w, frame_h),
            Self::from_face_roi,
        )
    }

    /// Converts this continuous crop into an integer [`FaceRoi`] clamped to `frame_w x frame_h`.
    #[must_use]
    pub fn to_clamped_face_roi(self, frame_w: u32, frame_h: u32) -> FaceRoi {
        if frame_w == 0 || frame_h == 0 {
            return FaceRoi {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            };
        }
        let max_x = frame_w.saturating_sub(1);
        let max_y = frame_h.saturating_sub(1);
        let x0 = f32_to_u32_round_clamped(self.x.max(0.0), max_x);
        let y0 = f32_to_u32_round_clamped(self.y.max(0.0), max_y);
        let x1 = f32_to_u32_round_clamped((self.x + self.side_px).max(0.0), frame_w);
        let y1 = f32_to_u32_round_clamped((self.y + self.side_px).max(0.0), frame_h);
        FaceRoi {
            x: x0,
            y: y0,
            width: x1.saturating_sub(x0).max(1),
            height: y1.saturating_sub(y0).max(1),
        }
    }
}

/// Maps a normalized full-frame point `[0, 1]^2` into crop-local normalized `[0, 1]^2` coordinates.
#[must_use]
pub fn map_frame_point(
    frame_uv: [f32; 2],
    crop: SquareCrop,
    frame_w: u32,
    frame_h: u32,
) -> [f32; 2] {
    let fw = u32_to_f32(frame_w).max(1.0);
    let fh = u32_to_f32(frame_h).max(1.0);
    let side = crop.side_px.max(1e-6);
    [
        frame_uv[0].mul_add(fw, -crop.x) / side,
        frame_uv[1].mul_add(fh, -crop.y) / side,
    ]
}

/// Reprojects a crop-local normalized point `[0, 1]^2` back into full-frame normalized `[0, 1]^2`.
#[must_use]
pub fn unmap_crop_point(
    local_uv: [f32; 2],
    crop: SquareCrop,
    frame_w: u32,
    frame_h: u32,
) -> [f32; 2] {
    let fw = u32_to_f32(frame_w).max(1.0);
    let fh = u32_to_f32(frame_h).max(1.0);
    [
        local_uv[0].mul_add(crop.side_px, crop.x) / fw,
        local_uv[1].mul_add(crop.side_px, crop.y) / fh,
    ]
}

/// Reprojects a crop-local 3D landmark into full-frame normalized coordinates, scaling `z` by `side_px / frame_w`.
#[must_use]
pub fn unmap_crop_point_3d(local: Vec3, crop: SquareCrop, frame_w: u32, frame_h: u32) -> Vec3 {
    let uv = unmap_crop_point([local.x, local.y], crop, frame_w, frame_h);
    let fw = u32_to_f32(frame_w).max(1.0);
    Vec3::new(uv[0], uv[1], local.z * (crop.side_px / fw))
}

/// Converts a `u32` pixel count safely to `f32` via `f64_to_f32` without lossy `as` casts.
#[must_use]
pub fn u32_to_f32(px: u32) -> f32 {
    f64_to_f32(f64::from(px))
}

/// Computes a padded square [`FaceRoi`] from normalized `[0.0, 1.0]` previous-frame landmarks.
#[must_use]
pub fn roi_from_landmarks(
    landmarks_norm: &[(f32, f32)],
    frame_w: u32,
    frame_h: u32,
) -> Option<FaceRoi> {
    if landmarks_norm.is_empty() || frame_w == 0 || frame_h == 0 {
        return None;
    }
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for &(lx, ly) in landmarks_norm {
        if lx.is_finite() && ly.is_finite() {
            min_x = min_x.min(lx.clamp(0.0, 1.0));
            min_y = min_y.min(ly.clamp(0.0, 1.0));
            max_x = max_x.max(lx.clamp(0.0, 1.0));
            max_y = max_y.max(ly.clamp(0.0, 1.0));
        }
    }
    if !min_x.is_finite() || !max_x.is_finite() {
        return None;
    }
    let (fw, fh) = (u32_to_f32(frame_w), u32_to_f32(frame_h));
    let side = ((max_x - min_x) * fw)
        .max((max_y - min_y) * fh)
        .mul_add(1.35, 16.0)
        .min(fw.min(fh));
    let cx = f32::midpoint(min_x, max_x) * fw;
    let cy = f32::midpoint(min_y, max_y) * fh;
    let x = f32_to_u32_round_clamped(side.mul_add(-0.5, cx).max(0.0), frame_w.saturating_sub(1));
    let y = f32_to_u32_round_clamped(side.mul_add(-0.5, cy).max(0.0), frame_h.saturating_sub(1));
    let side_px = f32_to_u32_round_clamped(side, frame_w.min(frame_h)).max(1);
    Some(FaceRoi {
        x,
        y,
        width: side_px.min(frame_w.saturating_sub(x)).max(1),
        height: side_px.min(frame_h.saturating_sub(y)).max(1),
    })
}

#[cfg(test)]
mod tests {
    use super::{SquareCrop, map_frame_point, roi_from_landmarks, unmap_crop_point};

    #[test]
    fn roundtrips_square_crop_mapping_and_computes_roi() {
        let crop = SquareCrop::enclosing_letterbox(640, 480);
        assert!((crop.side_px - 640.0).abs() < 1e-5);
        let back = unmap_crop_point(
            map_frame_point([0.25, 0.75], crop, 640, 480),
            crop,
            640,
            480,
        );
        assert!((back[0] - 0.25).abs() < 1e-5 && (back[1] - 0.75).abs() < 1e-5);
        let roi = roi_from_landmarks(&[(0.25, 0.25), (0.75, 0.75)], 640, 480);
        assert!(matches!(roi, Some(r) if r.width > 200 && r.height > 200));
        assert!(roi_from_landmarks(&[], 640, 480).is_none());
    }
}
