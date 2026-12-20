//! Pixel luminance, RGB mean, and Cyan `SpringBone` centroid metrics for `206b` E2E tests.

use crate::e2e_harness::pixels::{PixelRect, is_vivid_cyan};

/// Normalized fractional box inside a `(width, height)` target image.
#[derive(Debug, Clone, Copy)]
pub struct FracBox {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

/// Converts a normalized [`FracBox`] into clamped integer [`PixelRect`] bounds.
pub fn frac_rect(size: (u32, u32), box_f: FracBox) -> PixelRect {
    let wf = f32::from(u16::try_from(size.0).unwrap_or(1280));
    let hf = f32::from(u16::try_from(size.1).unwrap_or(720));
    PixelRect {
        x0: vstrem_tokens::f32_to_u32_round_clamped(wf * box_f.x0, size.0),
        y0: vstrem_tokens::f32_to_u32_round_clamped(hf * box_f.y0, size.1),
        x1: vstrem_tokens::f32_to_u32_round_clamped(wf * box_f.x1, size.0),
        y1: vstrem_tokens::f32_to_u32_round_clamped(hf * box_f.y1, size.1),
    }
}

/// Mean RGB & perceptual luminance of opaque pixels inside a [`PixelRect`].
#[derive(Debug, Clone, Copy, Default)]
pub struct RegionRgbMean {
    pub r: f32,
    pub b: f32,
    pub luma: f32,
}

/// Computes mean RGB and Rec.709 luminance over opaque pixels (`alpha > 20`) inside `region`.
pub fn mean_opaque_rgb(rgba: &[u8], img_w: u32, region: PixelRect) -> RegionRgbMean {
    let stride = usize::try_from(img_w).unwrap_or(0);
    let mut r_sum = 0_u64;
    let mut g_sum = 0_u64;
    let mut b_sum = 0_u64;
    let mut count = 0_usize;
    for y in region.y0..region.y1 {
        for x in region.x0..region.x1 {
            let idx =
                (usize::try_from(y).unwrap_or(0) * stride + usize::try_from(x).unwrap_or(0)) * 4;
            if let Some(px) = rgba.get(idx..idx + 4)
                && px[3] > 20
            {
                r_sum += u64::from(px[0]);
                g_sum += u64::from(px[1]);
                b_sum += u64::from(px[2]);
                count += 1;
            }
        }
    }
    if count == 0 {
        return RegionRgbMean::default();
    }
    let denom = f64::from(u32::try_from(count).unwrap_or(u32::MAX));
    let r = vstrem_tokens::f64_to_f32(f64::from(u32::try_from(r_sum).unwrap_or(u32::MAX)) / denom);
    let g = vstrem_tokens::f64_to_f32(f64::from(u32::try_from(g_sum).unwrap_or(u32::MAX)) / denom);
    let b = vstrem_tokens::f64_to_f32(f64::from(u32::try_from(b_sum).unwrap_or(u32::MAX)) / denom);
    let luma = 0.2126_f32.mul_add(r, 0.7152_f32.mul_add(g, 0.0722 * b));
    RegionRgbMean { r, b, luma }
}

/// Computes the horizontal centroid (`mean_x`, `count`) of vivid Cyan pixels inside `region`.
pub fn cyan_centroid_x(rgba: &[u8], img_w: u32, region: PixelRect) -> Option<(f32, usize)> {
    let stride = usize::try_from(img_w).unwrap_or(0);
    let (mut x_sum, mut count) = (0_u64, 0_usize);
    for y in region.y0..region.y1 {
        for x in region.x0..region.x1 {
            let idx =
                (usize::try_from(y).unwrap_or(0) * stride + usize::try_from(x).unwrap_or(0)) * 4;
            if let Some(px) = rgba.get(idx..idx + 4)
                && px[3] > 20
                && is_vivid_cyan(px)
            {
                x_sum += u64::from(x);
                count += 1;
            }
        }
    }
    if count == 0 {
        return None;
    }
    let mean_x = vstrem_tokens::f64_to_f32(
        f64::from(u32::try_from(x_sum).unwrap_or(u32::MAX))
            / f64::from(u32::try_from(count).unwrap_or(u32::MAX)),
    );
    Some((mean_x, count))
}

#[test]
fn frac_rect_scales_and_clamps_bounds() {
    let r = frac_rect(
        (1000, 500),
        FracBox {
            x0: 0.25,
            x1: 0.75,
            y0: 0.2,
            y1: 0.8,
        },
    );
    assert_eq!((r.x0, r.x1), (250, 750));
    assert_eq!((r.y0, r.y1), (100, 400));
}
