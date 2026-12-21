//! Pure bilinear `RGB8 -> f32 [0.0, 1.0]` NCHW/NHWC crop resampler.

use vstrem_tokens::{f32_to_usize_round_clamped, f64_to_f32};

use crate::preprocess::{CropSpec, SquareCrop, TensorLayout, u32_to_f32};

/// Crops an `RGB8` frame according to `spec` using a bilinear isotropic [`SquareCrop`] resampler.
#[must_use]
pub fn crop_and_resize_tensor(rgb: &[u8], spec: CropSpec) -> Vec<f32> {
    let crop = SquareCrop::resolve(spec.roi, spec.src_w, spec.src_h);
    crop_and_resize_bilinear(rgb, crop, spec)
}

/// Crops an `RGB8` image using an isotropic [`SquareCrop`] and resizes with bilinear interpolation.
#[must_use]
pub fn crop_and_resize_bilinear(rgb: &[u8], crop: SquareCrop, spec: CropSpec) -> Vec<f32> {
    let dst_u32 = spec.target_size.max(1);
    let dst = usize::try_from(dst_u32).unwrap_or(1);
    let plane = dst.saturating_mul(dst);
    let mut tensor = vec![0.0_f32; plane.saturating_mul(3)];
    let src_w = usize::try_from(spec.src_w).unwrap_or(0);
    let src_h = usize::try_from(spec.src_h).unwrap_or(0);
    if src_w == 0 || src_h == 0 || rgb.len() < src_w.saturating_mul(src_h).saturating_mul(3) {
        return tensor;
    }
    let dims = SrcDims {
        w: src_w,
        h: src_h,
        wf: u32_to_f32(spec.src_w),
        hf: u32_to_f32(spec.src_h),
    };
    let inv_dst = 1.0 / u32_to_f32(dst_u32);
    let mut out = TensorOut {
        data: &mut tensor,
        plane,
        layout: spec.layout,
    };
    for dy in 0..dst {
        let v = (f64_to_f32(f64::from(u32::try_from(dy).unwrap_or(0))) + 0.5) * inv_dst;
        let sy = v.mul_add(crop.side_px, crop.y) - 0.5;
        let dy_row = dy * dst;
        for dx in 0..dst {
            let u = (f64_to_f32(f64::from(u32::try_from(dx).unwrap_or(0))) + 0.5) * inv_dst;
            let sx = u.mul_add(crop.side_px, crop.x) - 0.5;
            let pixel = sample_bilinear_rgb(rgb, dims, sx, sy);
            write_pixel(&mut out, dy_row + dx, pixel);
        }
    }
    tensor
}

#[derive(Clone, Copy)]
struct SrcDims {
    w: usize,
    h: usize,
    wf: f32,
    hf: f32,
}

struct TensorOut<'a> {
    data: &'a mut [f32],
    plane: usize,
    layout: TensorLayout,
}

fn sample_bilinear_rgb(rgb: &[u8], dims: SrcDims, sx: f32, sy: f32) -> [f32; 3] {
    if sx < -0.5 || sx > dims.wf - 0.5 || sy < -0.5 || sy > dims.hf - 0.5 {
        return [0.0, 0.0, 0.0];
    }
    let limit_col = (dims.wf - 1.0).max(0.0);
    let limit_row = (dims.hf - 1.0).max(0.0);
    let cx = sx.clamp(0.0, limit_col);
    let cy = sy.clamp(0.0, limit_row);

    let max_x = dims.w.saturating_sub(1);
    let max_y = dims.h.saturating_sub(1);
    let x0 = f32_to_usize_round_clamped(cx.floor(), max_x);
    let y0 = f32_to_usize_round_clamped(cy.floor(), max_y);
    let x1 = (x0 + 1).min(max_x);
    let y1 = (y0 + 1).min(max_y);

    let fx = cx - cx.floor();
    let fy = cy - cy.floor();
    let w00 = (1.0 - fx) * (1.0 - fy);
    let w10 = fx * (1.0 - fy);
    let w01 = (1.0 - fx) * fy;
    let w11 = fx * fy;

    let p00 = read_rgb_f32(rgb, (y0 * dims.w + x0) * 3);
    let p10 = read_rgb_f32(rgb, (y0 * dims.w + x1) * 3);
    let p01 = read_rgb_f32(rgb, (y1 * dims.w + x0) * 3);
    let p11 = read_rgb_f32(rgb, (y1 * dims.w + x1) * 3);
    [
        w00.mul_add(
            p00[0],
            w10.mul_add(p10[0], w01.mul_add(p01[0], w11 * p11[0])),
        ),
        w00.mul_add(
            p00[1],
            w10.mul_add(p10[1], w01.mul_add(p01[1], w11 * p11[1])),
        ),
        w00.mul_add(
            p00[2],
            w10.mul_add(p10[2], w01.mul_add(p01[2], w11 * p11[2])),
        ),
    ]
}

fn read_rgb_f32(rgb: &[u8], idx: usize) -> [f32; 3] {
    const INV_255: f32 = 1.0 / 255.0;
    if idx + 2 >= rgb.len() {
        return [0.0, 0.0, 0.0];
    }
    [
        f32::from(rgb[idx]) * INV_255,
        f32::from(rgb[idx + 1]) * INV_255,
        f32::from(rgb[idx + 2]) * INV_255,
    ]
}

const fn write_pixel(out: &mut TensorOut<'_>, dst_idx: usize, pixel: [f32; 3]) {
    match out.layout {
        TensorLayout::Nchw => {
            out.data[dst_idx] = pixel[0];
            out.data[out.plane + dst_idx] = pixel[1];
            out.data[out.plane * 2 + dst_idx] = pixel[2];
        }
        TensorLayout::Nhwc => {
            let base = dst_idx * 3;
            out.data[base] = pixel[0];
            out.data[base + 1] = pixel[1];
            out.data[base + 2] = pixel[2];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SquareCrop, crop_and_resize_bilinear, crop_and_resize_tensor};
    use crate::preprocess::{CropSpec, FaceRoi, TensorLayout};

    #[test]
    fn resizes_rgb_with_bilinear_letterbox_to_nchw_and_nhwc() {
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
        assert!((tensor[0] - 1.0).abs() < 1e-5 && (tensor[5] - 1.0).abs() < 1e-5);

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
        assert!(cropped[0].abs() < 1e-5 && (cropped[1] - 1.0).abs() < 1e-5);

        let bars = vec![255_u8; 4 * 2 * 3];
        let lb = crop_and_resize_bilinear(
            &bars,
            SquareCrop::enclosing_letterbox(4, 2),
            CropSpec {
                src_w: 4,
                src_h: 2,
                roi: None,
                target_size: 4,
                layout: TensorLayout::Nhwc,
            },
        );
        assert!(lb[0].abs() < 1e-6 && (lb[4 * 3] - 1.0).abs() < 1e-5);
    }
}
