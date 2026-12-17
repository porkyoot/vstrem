//! Pure CPU frame preprocessing: ROI crop tracking and NCHW/NHWC `[0.0, 1.0]` tensor resizing.

/// Rectangular face Region of Interest (ROI) in source frame pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// Optional face ROI (`None` uses the full frame).
    pub roi: Option<FaceRoi>,
    /// Target square tensor edge length in pixels (e.g. `192` or `256`).
    pub target_size: u32,
    /// Output tensor channel layout (`Nchw` or `Nhwc`).
    pub layout: TensorLayout,
}

/// Crops an `RGB8` frame according to `spec` and resizes into a `[0.0, 1.0]` normalized `f32` tensor.
#[must_use]
pub fn crop_and_resize_tensor(rgb: &[u8], spec: CropSpec) -> Vec<f32> {
    let dst_u32 = spec.target_size.max(1);
    let dst = usize::try_from(dst_u32).unwrap_or(1);
    let plane = dst.saturating_mul(dst);
    let mut tensor = vec![0.0_f32; plane.saturating_mul(3)];
    let expected = usize::try_from(spec.src_w)
        .unwrap_or(0)
        .saturating_mul(usize::try_from(spec.src_h).unwrap_or(0))
        .saturating_mul(3);
    if spec.src_w == 0 || spec.src_h == 0 || rgb.len() < expected {
        return tensor;
    }
    let box_roi = clamp_roi(spec.roi, spec.src_w, spec.src_h);
    let src_w_usize = usize::try_from(spec.src_w).unwrap_or(1);
    let mut out = TensorOut {
        data: &mut tensor,
        plane,
        layout: spec.layout,
    };
    for dy in 0..dst_u32 {
        let sy = box_roi
            .y
            .saturating_add(dy.saturating_mul(box_roi.height) / dst_u32)
            .min(spec.src_h - 1);
        let sy_row = usize::try_from(sy).unwrap_or(0) * src_w_usize;
        let dy_row = usize::try_from(dy).unwrap_or(0) * dst;
        for dx in 0..dst_u32 {
            let sx = box_roi
                .x
                .saturating_add(dx.saturating_mul(box_roi.width) / dst_u32)
                .min(spec.src_w - 1);
            let src_idx = (sy_row + usize::try_from(sx).unwrap_or(0)) * 3;
            let dst_idx = dy_row + usize::try_from(dx).unwrap_or(0);
            write_pixel(&mut out, rgb, src_idx, dst_idx);
        }
    }
    tensor
}

struct TensorOut<'a> {
    data: &'a mut [f32],
    plane: usize,
    layout: TensorLayout,
}

fn write_pixel(out: &mut TensorOut<'_>, rgb: &[u8], src_idx: usize, dst_idx: usize) {
    if src_idx + 2 >= rgb.len() {
        return;
    }
    let red = f32::from(rgb[src_idx]) / 255.0;
    let green = f32::from(rgb[src_idx + 1]) / 255.0;
    let blue = f32::from(rgb[src_idx + 2]) / 255.0;
    match out.layout {
        TensorLayout::Nchw => {
            out.data[dst_idx] = red;
            out.data[out.plane + dst_idx] = green;
            out.data[out.plane * 2 + dst_idx] = blue;
        }
        TensorLayout::Nhwc => {
            let base = dst_idx * 3;
            out.data[base] = red;
            out.data[base + 1] = green;
            out.data[base + 2] = blue;
        }
    }
}

/// Computes a padded square [`FaceRoi`] from normalized `[0.0, 1.0]` previous-frame landmarks
/// so full-frame detection is avoided on consecutive frames.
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
    let fw = f32::from(u16::try_from(frame_w.min(u32::from(u16::MAX))).unwrap_or(u16::MAX));
    let fh = f32::from(u16::try_from(frame_h.min(u32::from(u16::MAX))).unwrap_or(u16::MAX));
    let side = ((max_x - min_x) * fw)
        .max((max_y - min_y) * fh)
        .mul_add(1.35, 16.0)
        .min(fw.min(fh));
    let cx = f32::midpoint(min_x, max_x) * fw;
    let cy = f32::midpoint(min_y, max_y) * fh;
    let x = f32_to_u32_clamped(
        f32::mul_add(side, -0.5, cx).max(0.0),
        frame_w.saturating_sub(1),
    );
    let y = f32_to_u32_clamped(
        f32::mul_add(side, -0.5, cy).max(0.0),
        frame_h.saturating_sub(1),
    );
    let side_px = f32_to_u32_clamped(side, frame_w.min(frame_h)).max(1);
    Some(FaceRoi {
        x,
        y,
        width: side_px.min(frame_w.saturating_sub(x)).max(1),
        height: side_px.min(frame_h.saturating_sub(y)).max(1),
    })
}

fn clamp_roi(roi: Option<FaceRoi>, src_w: u32, src_h: u32) -> FaceRoi {
    let Some(r) = roi else {
        return FaceRoi {
            x: 0,
            y: 0,
            width: src_w,
            height: src_h,
        };
    };
    let x = r.x.min(src_w.saturating_sub(1));
    let y = r.y.min(src_h.saturating_sub(1));
    FaceRoi {
        x,
        y,
        width: r.width.max(1).min(src_w.saturating_sub(x)).max(1),
        height: r.height.max(1).min(src_h.saturating_sub(y)).max(1),
    }
}

fn f32_to_u32_clamped(val: f32, max_val: u32) -> u32 {
    if !val.is_finite() || val <= 0.0 {
        return 0;
    }
    let mut rem = val.round();
    let mut acc: u32 = 0;
    for shift in (0..16).rev() {
        let bit = 1_u16 << shift;
        let step = f32::from(bit);
        if rem >= step {
            rem -= step;
            acc = acc.saturating_add(u32::from(bit));
        }
    }
    acc.min(max_val)
}

#[cfg(test)]
mod tests {
    use super::{CropSpec, FaceRoi, TensorLayout, crop_and_resize_tensor, roi_from_landmarks};

    #[test]
    fn resizes_rgb_to_nchw_and_nhwc_and_tracks_landmark_roi() {
        let rgb = vec![255, 0, 128, 0, 255, 0, 0, 0, 255, 128, 128, 128];
        let tensor = crop_and_resize_tensor(
            &rgb,
            CropSpec {
                src_w: 2,
                src_h: 2,
                roi: None,
                target_size: 2,
                layout: TensorLayout::Nchw,
            },
        );
        assert_eq!(tensor.len(), 12);
        assert!((tensor[0] - 1.0).abs() < 1e-5);
        assert!((tensor[5] - 1.0).abs() < 1e-5);

        let cropped = crop_and_resize_tensor(
            &rgb,
            CropSpec {
                src_w: 2,
                src_h: 2,
                roi: Some(FaceRoi {
                    x: 1,
                    y: 0,
                    width: 1,
                    height: 1,
                }),
                target_size: 1,
                layout: TensorLayout::Nhwc,
            },
        );
        assert!((cropped[0]).abs() < 1e-5);
        assert!((cropped[1] - 1.0).abs() < 1e-5);

        let roi = roi_from_landmarks(&[(0.25, 0.25), (0.75, 0.75)], 640, 480);
        assert!(matches!(roi, Some(r) if r.width > 200 && r.height > 200));
        assert!(roi_from_landmarks(&[], 640, 480).is_none());
    }
}
