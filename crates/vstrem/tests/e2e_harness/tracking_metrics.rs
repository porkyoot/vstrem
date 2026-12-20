//! Pure pixel measurement oracles for `gui_e2e_tracking_and_bones` (`206c`).

use vstrem_ui_layout::ControlBounds;

use crate::e2e_harness::E2E_W;
use crate::e2e_harness::pixels::PixelRect;

/// 2D silhouette pixel centroid and opaque sample count.
#[derive(Debug, Clone, Copy)]
pub struct Centroid2D {
    pub x: f32,
    pub y: f32,
    pub count: usize,
}

/// Measures the Cyan ghost-bar fill fraction `[0.0, 1.0]` along the track of a `GhostThresholdComparator`.
pub fn measure_ghost_bar_fill_ratio(rgba: &[u8], ctrl: ControlBounds, thr_norm: f32) -> f32 {
    let track_min = ctrl.x + 128.0;
    let track_max = (ctrl.x + ctrl.width - 64.0).max(track_min + 40.0);
    let track_w = (track_max - track_min).max(1.0);
    let y = vstrem_tokens::f32_to_u32_round_clamped(ctrl.y + 58.0, 999);
    let bg_x = vstrem_tokens::f32_to_u32_round_clamped(track_max - 6.0, E2E_W - 1);
    let bg_idx = (usize::try_from(y).unwrap_or(0) * usize::try_from(E2E_W).unwrap_or(0)
        + usize::try_from(bg_x).unwrap_or(0))
        * 4;
    let Some(bg_rgb) = rgba.get(bg_idx..bg_idx + 3) else {
        return 0.0;
    };
    let thr_x = thr_norm.mul_add(track_w, track_min);
    let x0 = vstrem_tokens::f32_to_u32_round_clamped(track_min + 4.0, E2E_W - 1);
    let x1 = vstrem_tokens::f32_to_u32_round_clamped(track_max - 8.0, E2E_W - 1);
    let mut rightmost = x0;
    for x in x0..x1 {
        let xf = f32::from(u16::try_from(x).unwrap_or(0));
        if (xf - thr_x).abs() < 6.0 {
            continue;
        }
        let idx = (usize::try_from(y).unwrap_or(0) * usize::try_from(E2E_W).unwrap_or(0)
            + usize::try_from(x).unwrap_or(0))
            * 4;
        if let Some(px) = rgba.get(idx..idx + 3)
            && px[1] > bg_rgb[1].saturating_add(12)
            && px[2] > bg_rgb[2].saturating_add(10)
        {
            rightmost = x;
        }
    }
    ((f32::from(u16::try_from(rightmost).unwrap_or(0)) - track_min) / track_w).clamp(0.0, 1.0)
}

/// Counts Solarized Green (`#859900`) detection pixels inside an `ExpressionDetectEditTile`.
pub fn count_solarized_green_pixels(rgba: &[u8], ctrl: ControlBounds) -> usize {
    let x0 = vstrem_tokens::f32_to_u32_round_clamped(ctrl.x, E2E_W - 1);
    let y0 = vstrem_tokens::f32_to_u32_round_clamped(ctrl.y, 999);
    let x1 = vstrem_tokens::f32_to_u32_round_clamped(ctrl.x + ctrl.width, E2E_W);
    let y1 = vstrem_tokens::f32_to_u32_round_clamped(ctrl.y + ctrl.height, 1000);
    let stride = usize::try_from(E2E_W).unwrap_or(0);
    let mut count = 0_usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let idx =
                (usize::try_from(y).unwrap_or(0) * stride + usize::try_from(x).unwrap_or(0)) * 4;
            if let Some(px) = rgba.get(idx..idx + 3)
                && px[1] > 110
                && px[0] > 85
                && px[2] < 55
                && px[1] > px[0]
            {
                count += 1;
            }
        }
    }
    count
}

/// Computes the horizontal centroid X of vivid Magenta head-visor pixels on a transparent target.
pub fn magenta_visor_centroid_x(rgba: &[u8], width: u32, height: u32) -> Option<(f32, usize)> {
    let stride = usize::try_from(width).unwrap_or(0);
    let (mut sum_x, mut cnt) = (0.0_f64, 0_usize);
    for y in 0..height {
        for x in 0..width {
            let idx =
                (usize::try_from(y).unwrap_or(0) * stride + usize::try_from(x).unwrap_or(0)) * 4;
            if let Some(px) = rgba.get(idx..idx + 4)
                && px[3] > 200
                && px[0] > 140
                && px[2] > 90
                && px[1] < 95
            {
                sum_x += f64::from(x);
                cnt += 1;
            }
        }
    }
    (cnt > 0).then(|| {
        let denom = f64::from(u32::try_from(cnt).unwrap_or(u32::MAX));
        (vstrem_tokens::f64_to_f32(sum_x / denom), cnt)
    })
}

/// Computes the opaque silhouette centroid inside `region` of a transparent target.
pub fn opaque_centroid(rgba: &[u8], width: u32, region: PixelRect) -> Option<Centroid2D> {
    let stride = usize::try_from(width).unwrap_or(0);
    let mut sx = 0.0_f64;
    let mut sy = 0.0_f64;
    let mut count = 0_usize;
    for y in region.y0..region.y1 {
        for x in region.x0..region.x1 {
            let idx =
                (usize::try_from(y).unwrap_or(0) * stride + usize::try_from(x).unwrap_or(0)) * 4;
            if let Some(px) = rgba.get(idx..idx + 4)
                && px[3] > 200
            {
                sx += f64::from(x);
                sy += f64::from(y);
                count += 1;
            }
        }
    }
    if count == 0 {
        return None;
    }
    let n = f64::from(u32::try_from(count).unwrap_or(u32::MAX));
    Some(Centroid2D {
        x: vstrem_tokens::f64_to_f32(sx / n),
        y: vstrem_tokens::f64_to_f32(sy / n),
        count,
    })
}

#[test]
fn opaque_centroid_computes_exact_2d_center() {
    let mut buf = vec![0_u8; 64];
    for (x, y) in [(1_usize, 2_usize), (3, 2)] {
        let i = (y * 4 + x) * 4;
        buf[i..i + 4].copy_from_slice(&[200, 200, 200, 255]);
    }
    let rect = PixelRect {
        x0: 0,
        y0: 0,
        x1: 4,
        y1: 4,
    };
    assert!(matches!(
        opaque_centroid(&buf, 4, rect),
        Some(v) if v.count == 2 && (v.x - 2.0).abs() < 1e-4 && (v.y - 2.0).abs() < 1e-4
    ));
}
