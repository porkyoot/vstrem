//! Roll-invariant Euclidean `ARKit` blendshape and 478-landmark iris gaze solver.

use glam::{Vec2, Vec3};
use vstrem_core::tracking::blendshape_index;
use vstrem_domain::ArkitBlendshape;

use crate::preprocess::u32_to_f32;

const IRIS_LANDMARK_COUNT: usize = 478;

/// Computes core `ARKit` blendshapes using Euclidean metric distances normalized by rigid `eye_span`.
#[must_use]
pub fn solve_blendshapes(points: &[Vec3], frame_w: u32, frame_h: u32) -> [f32; 52] {
    let mut out = [0.0_f32; 52];
    if points.len() < 468 {
        return out;
    }
    let fw = u32_to_f32(frame_w).max(1.0);
    let fh = u32_to_f32(frame_h).max(1.0);
    let aspect = fh / fw;
    let p2 = |idx: usize| Vec2::new(points[idx].x, points[idx].y * aspect);

    let eye_span = (p2(263) - p2(33)).length().max(1e-4);
    apply_eye_blinks(&mut out, points, aspect, eye_span);
    apply_mouth_shapes(&mut out, points, aspect, eye_span);
    apply_brow_shapes(&mut out, points, aspect, eye_span);

    if points.len() >= IRIS_LANDMARK_COUNT {
        apply_iris_gaze(&mut out, points, aspect);
    }
    out
}

fn dist2(points: &[Vec3], a: usize, b: usize, aspect: f32) -> f32 {
    let pa = Vec2::new(points[a].x, points[a].y * aspect);
    let pb = Vec2::new(points[b].x, points[b].y * aspect);
    (pa - pb).length()
}

fn apply_eye_blinks(out: &mut [f32; 52], points: &[Vec3], aspect: f32, eye_span: f32) {
    let left_open = dist2(points, 159, 145, aspect) / eye_span;
    let right_open = dist2(points, 386, 374, aspect) / eye_span;
    out[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] =
        (1.0 - (left_open / 0.11)).clamp(0.0, 1.0);
    out[blendshape_index(ArkitBlendshape::EyeBlinkRight)] =
        (1.0 - (right_open / 0.11)).clamp(0.0, 1.0);
}

fn apply_mouth_shapes(out: &mut [f32; 52], points: &[Vec3], aspect: f32, eye_span: f32) {
    let mouth_open = dist2(points, 14, 13, aspect) / eye_span;
    let jaw = ((mouth_open - 0.04) / 0.40).clamp(0.0, 1.0);
    out[blendshape_index(ArkitBlendshape::JawOpen)] = jaw;

    let mouth_width = dist2(points, 291, 61, aspect) / eye_span;
    let smile = ((mouth_width - 0.65) / 0.25).clamp(0.0, 1.0);
    out[blendshape_index(ArkitBlendshape::MouthSmileLeft)] = smile;
    out[blendshape_index(ArkitBlendshape::MouthSmileRight)] = smile;

    let pucker = ((0.58 - mouth_width) / 0.22).clamp(0.0, 1.0);
    let funnel = ((mouth_open - 0.12) / 0.35).clamp(0.0, 1.0) * pucker;
    out[blendshape_index(ArkitBlendshape::MouthPucker)] = pucker;
    out[blendshape_index(ArkitBlendshape::MouthFunnel)] = funnel.clamp(0.0, 1.0);
}

fn apply_brow_shapes(out: &mut [f32; 52], points: &[Vec3], aspect: f32, eye_span: f32) {
    let left_brow = dist2(points, 107, 133, aspect) / eye_span;
    let right_brow = dist2(points, 336, 362, aspect) / eye_span;
    let inner_up = ((f32::midpoint(left_brow, right_brow) - 0.22) / 0.14).clamp(0.0, 1.0);
    out[blendshape_index(ArkitBlendshape::BrowInnerUp)] = inner_up;
}

fn apply_iris_gaze(out: &mut [f32; 52], points: &[Vec3], aspect: f32) {
    let (lh, lv) = iris_ratio(points, aspect, [33, 133, 159, 145], 468);
    // For left eye, moving toward inner canthus (133) is LookInLeft; toward outer (33) is LookOutLeft.
    out[blendshape_index(ArkitBlendshape::EyeLookInLeft)] = lh.max(0.0);
    out[blendshape_index(ArkitBlendshape::EyeLookOutLeft)] = (-lh).max(0.0);
    out[blendshape_index(ArkitBlendshape::EyeLookUpLeft)] = lv.max(0.0);
    out[blendshape_index(ArkitBlendshape::EyeLookDownLeft)] = (-lv).max(0.0);

    let (rh, rv) = iris_ratio(points, aspect, [263, 362, 386, 374], 473);
    // For right eye, moving toward inner canthus (362) is LookInRight; toward outer (263) is LookOutRight.
    out[blendshape_index(ArkitBlendshape::EyeLookInRight)] = rh.max(0.0);
    out[blendshape_index(ArkitBlendshape::EyeLookOutRight)] = (-rh).max(0.0);
    out[blendshape_index(ArkitBlendshape::EyeLookUpRight)] = rv.max(0.0);
    out[blendshape_index(ArkitBlendshape::EyeLookDownRight)] = (-rv).max(0.0);
}

fn iris_ratio(points: &[Vec3], aspect: f32, socket: [usize; 4], iris_idx: usize) -> (f32, f32) {
    let p2 = |idx: usize| Vec2::new(points[idx].x, points[idx].y * aspect);
    let outer = p2(socket[0]);
    let inner = p2(socket[1]);
    let top = p2(socket[2]);
    let bottom = p2(socket[3]);
    let iris = p2(iris_idx);

    let center_h = outer.midpoint(inner);
    let center_v = top.midpoint(bottom);
    let axis_h = inner - outer;
    let axis_v = top - bottom;
    let half_w = (axis_h.length() * 0.5).max(1e-4);
    let half_h = (axis_v.length() * 0.5).max(1e-4);

    let rel_h = (iris - center_h).dot(axis_h.normalize_or_zero()) / half_w;
    let rel_v = (iris - center_v).dot(axis_v.normalize_or_zero()) / half_h;
    (rel_h.clamp(-1.0, 1.0), rel_v.clamp(-1.0, 1.0))
}

#[cfg(test)]
mod tests {
    use vstrem_core::tracking::blendshape_index;
    use vstrem_domain::ArkitBlendshape;

    use super::solve_blendshapes;

    fn open_eyes_face(roll_deg: f32, aspect: f32) -> Vec<glam::Vec3> {
        let mut pts = vec![glam::Vec3::new(0.5, 0.5, 0.0); 478];
        let angle = roll_deg.to_radians();
        let (sin_a, cos_a) = angle.sin_cos();
        let set_rel = |pts: &mut [glam::Vec3], idx: usize, x: f32, y: f32| {
            let rx = x.mul_add(cos_a, -y * sin_a);
            let ry = x.mul_add(sin_a, y * cos_a);
            pts[idx] = glam::Vec3::new(0.5 + rx, 0.5 + ry / aspect, 0.0);
        };
        set_rel(&mut pts, 33, -0.10, 0.0);
        set_rel(&mut pts, 133, -0.04, 0.0);
        set_rel(&mut pts, 362, 0.04, 0.0);
        set_rel(&mut pts, 263, 0.10, 0.0);
        // Open eyes: vertical aperture 0.032 / 0.20 = 0.16 (> 0.11 -> blink 0.0)
        set_rel(&mut pts, 159, -0.07, -0.016);
        set_rel(&mut pts, 145, -0.07, 0.016);
        set_rel(&mut pts, 386, 0.07, -0.016);
        set_rel(&mut pts, 374, 0.07, 0.016);
        set_rel(&mut pts, 468, -0.07, 0.0);
        set_rel(&mut pts, 473, 0.07, 0.0);
        set_rel(&mut pts, 13, 0.0, 0.08);
        set_rel(&mut pts, 14, 0.0, 0.082);
        set_rel(&mut pts, 61, -0.065, 0.08);
        set_rel(&mut pts, 291, 0.065, 0.08);
        set_rel(&mut pts, 107, -0.04, -0.044);
        set_rel(&mut pts, 336, 0.04, -0.044);
        pts
    }

    #[test]
    fn thirty_degree_roll_triggers_no_false_eye_blink() {
        let aspect = 480.0 / 640.0;
        let pts = open_eyes_face(30.0, aspect);
        let bs = solve_blendshapes(&pts, 640, 480);
        assert!(bs[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] < 1e-6);
        assert!(bs[blendshape_index(ArkitBlendshape::EyeBlinkRight)] < 1e-6);
    }

    #[test]
    fn detects_iris_gaze_direction_for_478_landmark_models() {
        let aspect = 480.0 / 640.0;
        let mut pts = open_eyes_face(0.0, aspect);
        pts[468].x += 0.015; // toward left inner canthus (133)
        let bs = solve_blendshapes(&pts, 640, 480);
        assert!(bs[blendshape_index(ArkitBlendshape::EyeLookInLeft)] > 0.3);
        assert!(bs[blendshape_index(ArkitBlendshape::EyeLookOutLeft)] < 1e-6);
    }
}
