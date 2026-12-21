//! Synthetic `CamdDebugFrame` generator and RGB pixel-matching helpers for `screen-06` E2E tests.

use vstrem_ipc::{CamdDebugFrame, CamdDebugMeta};

use crate::e2e_harness::pixels::PixelRect;
use crate::e2e_harness::{E2E_H, E2E_W};

/// Elliptical ring geometry for synthetic 468-point facial landmark generation.
#[derive(Clone, Copy)]
struct RingSpec {
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
}

/// RGB target and per-channel tolerance for framebuffer verification.
#[derive(Clone, Copy)]
pub struct RgbMatch {
    pub target: [u8; 3],
    pub tol: i32,
}

fn synthetic_test_pattern_rgb(width: u32, height: u32) -> Vec<u8> {
    let dw = usize::try_from(width).unwrap_or(1);
    let dh = usize::try_from(height).unwrap_or(1);
    let mut out = vec![0_u8; dw * dh * 3];
    for y in 0..dh {
        for x in 0..dw {
            let idx = (y * dw + x) * 3;
            let rgb: [u8; 3] = if x % 24 == 0 || y % 24 == 0 {
                [28, 62, 74]
            } else {
                [7, 44, 54]
            };
            out[idx..idx + 3].copy_from_slice(&rgb);
        }
    }
    out
}

fn fill_ring(pts: &mut [[f32; 2]], indices: &[usize], spec: RingSpec) {
    let n = f32::from(u16::try_from(indices.len()).unwrap_or(1));
    for (i, &idx) in indices.iter().enumerate() {
        let theta = (f32::from(u16::try_from(i).unwrap_or(0)) / n) * std::f32::consts::TAU;
        pts[idx] = [
            theta.cos().mul_add(spec.rx, spec.cx),
            theta.sin().mul_add(spec.ry, spec.cy),
        ];
    }
}

fn build_interior_pts() -> Vec<[f32; 2]> {
    let mut pts = vec![[0.50_f32, 0.48]; 468];
    for (i, pt) in pts.iter_mut().enumerate() {
        let u = f32::from(u16::try_from(i % 22).unwrap_or(0)) / 21.0;
        let v = f32::from(u16::try_from(i / 22).unwrap_or(0)) / 21.0;
        *pt = [(u - 0.5).mul_add(0.24, 0.50), (v - 0.5).mul_add(0.36, 0.48)];
    }
    pts
}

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
const OUTER_LIPS: [usize; 20] = [
    61, 146, 91, 181, 84, 17, 314, 405, 321, 375, 291, 409, 270, 269, 267, 0, 37, 39, 40, 185,
];

fn synthetic_landmarks_468(jaw_open: f32) -> Vec<[f32; 2]> {
    let mut pts = build_interior_pts();
    fill_ring(
        &mut pts,
        &OVAL,
        RingSpec {
            cx: 0.50,
            cy: 0.48,
            rx: 0.16,
            ry: 0.25,
        },
    );
    fill_ring(
        &mut pts,
        &L_EYE,
        RingSpec {
            cx: 0.435,
            cy: 0.43,
            rx: 0.032,
            ry: 0.015,
        },
    );
    fill_ring(
        &mut pts,
        &R_EYE,
        RingSpec {
            cx: 0.565,
            cy: 0.43,
            rx: 0.032,
            ry: 0.015,
        },
    );
    fill_ring(
        &mut pts,
        &OUTER_LIPS,
        RingSpec {
            cx: 0.50,
            cy: 0.59,
            rx: 0.062,
            ry: jaw_open.mul_add(0.045, 0.014),
        },
    );
    pts[1] = [0.51, 0.50];
    pts
}

/// Builds a synthetic [`CamdDebugFrame`] with open jaw, `FaceRoi`, and distinct raw/filtered Euler angles.
#[must_use]
pub fn synthetic_debug_frame(seq: u64, face_tracked: bool) -> CamdDebugFrame {
    CamdDebugFrame {
        meta: CamdDebugMeta {
            seq,
            frame_w: 640,
            frame_h: 480,
            thumb_w: 320,
            thumb_h: 240,
            confidence: if face_tracked { 0.94 } else { 0.31 },
            face_tracked,
            hold_frames: if face_tracked { 0 } else { 4 },
            capture_ms: 1.4,
            infer_ms: 4.2,
            roi_norm: [0.24, 0.16, 0.52, 0.68],
            raw_euler_deg: [14.0, -8.0, 5.0],
            filtered_euler_deg: [4.0, -2.0, 1.0],
            jaw_open: 0.68,
            blink_lr: [0.10, 0.12],
            mirror_x: true,
        },
        landmarks_norm: synthetic_landmarks_468(0.68),
        rgb_thumb: synthetic_test_pattern_rgb(320, 240),
    }
}

fn pixel_matches(rgba: &[u8], idx: usize, m: RgbMatch) -> bool {
    let Some(px) = rgba.get(idx..idx + 3) else {
        return false;
    };
    (i32::from(px[0]) - i32::from(m.target[0])).abs() <= m.tol
        && (i32::from(px[1]) - i32::from(m.target[1])).abs() <= m.tol
        && (i32::from(px[2]) - i32::from(m.target[2])).abs() <= m.tol
}

/// Counts pixels inside `rect` whose RGB channels fall within `m.tol` of `m.target`.
#[must_use]
pub fn count_matching_rgb_pixels(rgba: &[u8], width: u32, rect: PixelRect, m: RgbMatch) -> usize {
    let w = usize::try_from(width).unwrap_or(1);
    let mut hits = 0_usize;
    for y in rect.y0..rect.y1 {
        let row = usize::try_from(y).unwrap_or(0) * w;
        for x in rect.x0..rect.x1 {
            let idx = (row + usize::try_from(x).unwrap_or(0)) * 4;
            hits += usize::from(pixel_matches(rgba, idx, m));
        }
    }
    hits
}

/// Converts a solved `ControlBounds` into an integer [`PixelRect`] clamped to `E2E_W x E2E_H`.
#[must_use]
pub fn stage_pixel_rect(ctrl: &vstrem_ui_layout::ControlBounds) -> PixelRect {
    PixelRect {
        x0: vstrem_tokens::f32_to_u32_round_clamped(ctrl.x, E2E_W),
        y0: vstrem_tokens::f32_to_u32_round_clamped(ctrl.y, E2E_H),
        x1: vstrem_tokens::f32_to_u32_round_clamped(ctrl.x + ctrl.width, E2E_W),
        y1: vstrem_tokens::f32_to_u32_round_clamped(ctrl.y + ctrl.height, E2E_H),
    }
}

#[test]
fn synthetic_fixture_builds_valid_468_landmarks_and_rgb_thumb() {
    let f = synthetic_debug_frame(1, true);
    assert_eq!(f.landmarks_norm.len(), 468);
    assert_eq!(f.rgb_thumb.len(), 320 * 240 * 3);
    assert!(f.meta.face_tracked);
}
