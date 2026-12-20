//! Pixel color classification and region diffing for headless Studio E2E tests.

use vstrem_ui_layout::ControlBounds;

/// Pixel region rectangle in integer pixel coordinates.
#[derive(Debug, Clone, Copy)]
pub struct PixelRect {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

/// Color bucket counts inside a sampled [`PixelRect`].
#[derive(Debug, Clone, Copy, Default)]
pub struct ColorStats {
    pub red: usize,
    pub blue: usize,
    pub yellow: usize,
    pub cyan: usize,
    pub non_bg: usize,
}

/// Converts a solved control into a clamped [`PixelRect`] with optional inset.
pub fn control_pixel_rect(ctrl: ControlBounds, inset: f32, bounds: (u32, u32)) -> PixelRect {
    let x0 = vstrem_tokens::f32_to_u32_round_clamped((ctrl.x + inset).max(0.0), bounds.0);
    let y0 = vstrem_tokens::f32_to_u32_round_clamped((ctrl.y + inset).max(0.0), bounds.1);
    let x1 =
        vstrem_tokens::f32_to_u32_round_clamped((ctrl.x + ctrl.width - inset).max(0.0), bounds.0);
    let y1 =
        vstrem_tokens::f32_to_u32_round_clamped((ctrl.y + ctrl.height - inset).max(0.0), bounds.1);
    PixelRect {
        x0: x0.min(x1),
        y0: y0.min(y1),
        x1: x1.max(x0),
        y1: y1.max(y0),
    }
}

/// Counts vivid Red, Blue, Yellow, and Cyan pixels inside `region` of an RGBA8 buffer.
pub fn analyze_region_colors(rgba: &[u8], img_w: u32, region: PixelRect) -> ColorStats {
    let mut stats = ColorStats::default();
    let stride = usize::try_from(img_w).unwrap_or(0);
    for y in region.y0..region.y1 {
        for x in region.x0..region.x1 {
            let idx =
                (usize::try_from(y).unwrap_or(0) * stride + usize::try_from(x).unwrap_or(0)) * 4;
            if let Some(px) = rgba.get(idx..idx + 4)
                && px[3] >= 10
            {
                classify_pixel(px, &mut stats);
            }
        }
    }
    stats
}

const fn is_vivid_red(px: &[u8]) -> bool {
    px[0] > 150 && px[1] < 90 && px[2] < 90
}

const fn is_vivid_blue(px: &[u8]) -> bool {
    px[2] > 150 && px[0] < 95 && px[1] < 115
}

const fn is_vivid_yellow(px: &[u8]) -> bool {
    px[0] > 150 && px[1] > 140 && px[2] < 85
}

const fn is_vivid_cyan(px: &[u8]) -> bool {
    px[1] > 145 && px[2] > 150 && px[0] < 95
}

const fn classify_pixel(px: &[u8], stats: &mut ColorStats) {
    if is_vivid_red(px) {
        stats.red += 1;
        stats.non_bg += 1;
    } else if is_vivid_blue(px) {
        stats.blue += 1;
        stats.non_bg += 1;
    } else if is_vivid_yellow(px) {
        stats.yellow += 1;
        stats.non_bg += 1;
    } else if is_vivid_cyan(px) {
        stats.cyan += 1;
        stats.non_bg += 1;
    } else if px[0] > 120 && px[1] > 120 && px[2] > 120 {
        stats.non_bg += 1;
    }
}

/// Counts opaque non-transparent avatar pixels inside a transparent `LiveTarget` buffer.
pub fn count_opaque_pixels(rgba: &[u8]) -> usize {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] > 20)
        .count()
}

fn pixel_rgb_diff(a: &[u8], b: &[u8], idx: usize) -> Option<u32> {
    let pa = a.get(idx..idx + 3)?;
    let pb = b.get(idx..idx + 3)?;
    Some(
        u32::from(pa[0].abs_diff(pb[0]))
            + u32::from(pa[1].abs_diff(pb[1]))
            + u32::from(pa[2].abs_diff(pb[2])),
    )
}

/// Computes mean absolute RGB difference between two equal-sized RGBA buffers inside `region`.
pub fn region_mean_diff(a: &[u8], b: &[u8], img_w: u32, region: PixelRect) -> f32 {
    let stride = usize::try_from(img_w).unwrap_or(0);
    let mut sum: u32 = 0;
    let mut count: u32 = 0;
    for y in region.y0..region.y1 {
        for x in region.x0..region.x1 {
            let idx =
                (usize::try_from(y).unwrap_or(0) * stride + usize::try_from(x).unwrap_or(0)) * 4;
            if let Some(d) = pixel_rgb_diff(a, b, idx) {
                sum = sum.saturating_add(d);
                count = count.saturating_add(3);
            }
        }
    }
    if count == 0 {
        return 0.0;
    }
    vstrem_tokens::f64_to_f32(f64::from(sum) / f64::from(count))
}

#[test]
fn region_classifier_counts_primary_markers_and_opaque_pixels() {
    let buf = [
        220, 10, 10, 255, 10, 20, 220, 255, 220, 210, 10, 255, 0, 0, 0, 0,
    ];
    let rect = PixelRect {
        x0: 0,
        y0: 0,
        x1: 4,
        y1: 1,
    };
    let stats = analyze_region_colors(&buf, 4, rect);
    assert_eq!((stats.red, stats.blue, stats.yellow), (1, 1, 1));
    assert_eq!(count_opaque_pixels(&buf), 3);
}
