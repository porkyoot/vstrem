//! Synthetic test-pattern RGB8 generator and 468-point animated `MediaPipe` face mesh for `--synthetic`.

const OVAL: [usize; 36] = [
    10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288, 397, 365, 379, 378, 400, 377, 152,
    148, 176, 149, 150, 136, 172, 58, 132, 93, 234, 127, 162, 21, 54, 103, 67, 109,
];
const L_EYE: [usize; 16] = [
    33, 7, 163, 144, 145, 153, 154, 155, 133, 173, 157, 158, 159, 160, 161, 246,
];
const R_EYE: [usize; 16] = [
    263, 249, 390, 373, 374, 380, 381, 382, 362, 398, 384, 385, 386, 387, 388, 466,
];
const L_BROW: [usize; 10] = [70, 63, 105, 66, 107, 55, 65, 52, 53, 46];
const R_BROW: [usize; 10] = [300, 293, 334, 296, 336, 285, 295, 282, 283, 276];
const OUTER_LIPS: [usize; 20] = [
    61, 146, 91, 181, 84, 17, 314, 405, 321, 375, 291, 409, 270, 269, 267, 0, 37, 39, 40, 185,
];
const INNER_LIPS: [usize; 20] = [
    78, 95, 88, 178, 87, 14, 317, 402, 318, 324, 308, 415, 310, 311, 312, 13, 82, 81, 80, 191,
];
const NOSE: [usize; 10] = [168, 6, 197, 195, 5, 4, 1, 19, 94, 2];

/// Generates a crisp studio calibration grid test pattern in `RGB8` for `--synthetic` mode.
#[must_use]
pub fn build_synthetic_test_pattern_rgb(width: u32, height: u32, now_ms: u64) -> Vec<u8> {
    let dw = usize::try_from(width.max(1)).unwrap_or(1);
    let dh = usize::try_from(height.max(1)).unwrap_or(1);
    let mut out = vec![0_u8; dw.saturating_mul(dh).saturating_mul(3)];
    let scan_y = usize::try_from((now_ms / 24) % u64::from(height.max(1))).unwrap_or(0);
    for y in 0..dh {
        let is_grid_y = y % 24 == 0;
        let is_scan = y == scan_y || y + 1 == scan_y;
        for x in 0..dw {
            let is_grid_x = x % 24 == 0;
            let idx = (y * dw + x) * 3;
            let rgb: [u8; 3] = if is_scan {
                [38, 139, 210]
            } else if is_grid_x || is_grid_y {
                [28, 62, 74]
            } else {
                [7, 44, 54]
            };
            out[idx..idx + 3].copy_from_slice(&rgb);
        }
    }
    out
}

fn fill_contour_ring(pts: &mut [[f32; 2]], indices: &[usize], center: [f32; 2], radii: [f32; 2]) {
    let count = indices.len().max(1);
    for (i, &lm_idx) in indices.iter().enumerate() {
        if let Some(slot) = pts.get_mut(lm_idx) {
            let step = f32::from(u16::try_from(i).unwrap_or(0))
                / f32::from(u16::try_from(count).unwrap_or(1));
            let theta = step.mul_add(std::f32::consts::TAU, -std::f32::consts::FRAC_PI_2);
            *slot = [
                theta.cos().mul_add(radii[0], center[0]),
                theta.sin().mul_add(radii[1], center[1]),
            ];
        }
    }
}

#[derive(Clone, Copy)]
struct BrowSpan {
    start_x: f32,
    end_x: f32,
    y: f32,
}

fn fill_brow(pts: &mut [[f32; 2]], indices: &[usize], span: BrowSpan) {
    let denom = f32::from(u16::try_from(indices.len().saturating_sub(1).max(1)).unwrap_or(1));
    for (i, &idx) in indices.iter().enumerate() {
        let t = f32::from(u16::try_from(i).unwrap_or(0)) / denom;
        let arch = -(t * std::f32::consts::PI).sin() * 0.015;
        if let Some(slot) = pts.get_mut(idx) {
            *slot = [
                (span.end_x - span.start_x).mul_add(t, span.start_x),
                span.y + arch,
            ];
        }
    }
}

fn build_interior_grid(cx: f32, cy: f32) -> Vec<[f32; 2]> {
    let mut pts = vec![[cx, cy]; 468];
    for (i, pt) in pts.iter_mut().enumerate() {
        let u = f32::from(u16::try_from(i % 22).unwrap_or(0)) / 21.0;
        let v = f32::from(u16::try_from(i / 22).unwrap_or(0)) / 21.0;
        *pt = [(u - 0.5).mul_add(0.24, cx), (v - 0.5).mul_add(0.36, cy)];
    }
    pts
}

/// Generates 468 animated synthetic 2D normalized `[0..1]^2` `MediaPipe` landmarks for `--synthetic`.
#[must_use]
pub fn build_synthetic_face_landmarks(
    raw_euler_deg: [f32; 3],
    jaw_open: f32,
    blink_lr: [f32; 2],
) -> Vec<[f32; 2]> {
    let cx = (raw_euler_deg[0] / 90.0).mul_add(0.08, 0.50);
    let cy = (raw_euler_deg[1] / 90.0).mul_add(-0.06, 0.48);
    let mut pts = build_interior_grid(cx, cy);
    fill_contour_ring(&mut pts, &OVAL, [cx, cy], [0.16, 0.25]);
    fill_brow(
        &mut pts,
        &L_BROW,
        BrowSpan {
            start_x: cx - 0.10,
            end_x: cx - 0.03,
            y: cy - 0.10,
        },
    );
    fill_brow(
        &mut pts,
        &R_BROW,
        BrowSpan {
            start_x: cx + 0.10,
            end_x: cx + 0.03,
            y: cy - 0.10,
        },
    );
    let l_ry = (1.0 - blink_lr[0].clamp(0.0, 1.0)).mul_add(0.015, 0.003);
    let r_ry = (1.0 - blink_lr[1].clamp(0.0, 1.0)).mul_add(0.015, 0.003);
    fill_contour_ring(&mut pts, &L_EYE, [cx - 0.065, cy - 0.05], [0.032, l_ry]);
    fill_contour_ring(&mut pts, &R_EYE, [cx + 0.065, cy - 0.05], [0.032, r_ry]);
    let mouth_ry = jaw_open.clamp(0.0, 1.0).mul_add(0.045, 0.014);
    fill_contour_ring(&mut pts, &OUTER_LIPS, [cx, cy + 0.11], [0.062, mouth_ry]);
    fill_contour_ring(
        &mut pts,
        &INNER_LIPS,
        [cx, cy + 0.11],
        [0.042, mouth_ry * 0.6],
    );
    for (k, &idx) in NOSE.iter().enumerate() {
        let t = f32::from(u16::try_from(k).unwrap_or(0)) / 9.0;
        pts[idx] = [cx, (t - 0.35).mul_add(0.11, cy)];
    }
    pts[1] = [(raw_euler_deg[0] / 90.0).mul_add(0.03, cx), cy + 0.02];
    pts
}

#[cfg(test)]
mod tests {
    use super::{build_synthetic_face_landmarks, build_synthetic_test_pattern_rgb};

    #[test]
    fn generates_468_landmarks_and_test_pattern() {
        let pat = build_synthetic_test_pattern_rgb(64, 48, 240);
        assert_eq!(pat.len(), 64 * 48 * 3);
        let closed = build_synthetic_face_landmarks([0.0; 3], 0.0, [0.0, 0.0]);
        let open = build_synthetic_face_landmarks([8.0, -4.0, 2.0], 0.8, [0.5, 0.5]);
        assert_eq!(closed.len(), 468);
        assert_eq!(open.len(), 468);
        assert!((open[1][0] - closed[1][0]).abs() > 1e-4);
    }
}
