//! Canonical `MediaPipe` 468-point anatomical face contour tables and 3D pose triad painter.

use egui::{Color32, Pos2, Rect, Stroke};
use glam::{EulerRot, Quat, Vec3};
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::{CamdDebugView, PaintFrame};

const FACE_OVAL: &[usize] = &[
    10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288, 397, 365, 379, 378, 400, 377, 152,
    148, 176, 149, 150, 136, 172, 58, 132, 93, 234, 127, 162, 21, 54, 103, 67, 109, 10,
];
const LEFT_BROW: &[usize] = &[70, 63, 105, 66, 107, 55, 65, 52, 53, 46];
const RIGHT_BROW: &[usize] = &[300, 293, 334, 296, 336, 285, 295, 282, 283, 276];
const LEFT_EYE: &[usize] = &[
    33, 7, 163, 144, 145, 153, 154, 155, 133, 173, 157, 158, 159, 160, 161, 246, 33,
];
const RIGHT_EYE: &[usize] = &[
    263, 249, 390, 373, 374, 380, 381, 382, 362, 398, 384, 385, 386, 387, 388, 466, 263,
];
const NOSE_BRIDGE: &[usize] = &[168, 6, 197, 195, 5, 4, 1, 19, 94, 2];
const NOSE_BASE: &[usize] = &[98, 97, 2, 326, 327];
const OUTER_LIPS: &[usize] = &[
    61, 146, 91, 181, 84, 17, 314, 405, 321, 375, 291, 409, 270, 269, 267, 0, 37, 39, 40, 185, 61,
];
const INNER_LIPS: &[usize] = &[
    78, 95, 88, 178, 87, 14, 317, 402, 318, 324, 308, 415, 310, 311, 312, 13, 82, 81, 80, 191, 78,
];

/// Complete set of anatomical polylines rendered on `screen-06`.
pub(super) const ANATOMICAL_CONTOURS: &[&[usize]] = &[
    FACE_OVAL,
    LEFT_BROW,
    RIGHT_BROW,
    LEFT_EYE,
    RIGHT_EYE,
    NOSE_BRIDGE,
    NOSE_BASE,
    OUTER_LIPS,
    INNER_LIPS,
];

/// Crop and `FaceRoi` rectangles anchoring the dual 3D pose axes.
#[derive(Clone, Copy)]
pub(super) struct TriadBox {
    pub(super) crop: Rect,
    pub(super) roi: Rect,
}

#[derive(Clone, Copy)]
struct TriadSpec {
    scale: f32,
    width: f32,
    colors: [Color32; 3],
}

/// Projects a normalized `[0..1]^2` landmark into screen pixels inside `crop`.
pub(super) fn map_norm_pt(crop: Rect, pt: [f32; 2], mirror_x: bool) -> Pos2 {
    let nx = if mirror_x {
        1.0 - pt[0].clamp(0.0, 1.0)
    } else {
        pt[0].clamp(0.0, 1.0)
    };
    let ny = pt[1].clamp(0.0, 1.0);
    Pos2::new(
        crop.width().mul_add(nx, crop.min.x),
        crop.height().mul_add(ny, crop.min.y),
    )
}

fn paint_euler_triad(painter: &egui::Painter, origin: Pos2, euler_deg: [f32; 3], spec: TriadSpec) {
    let rot = Quat::from_euler(
        EulerRot::YXZ,
        euler_deg[0].to_radians(),
        euler_deg[1].to_radians(),
        euler_deg[2].to_radians(),
    );
    for (axis, color) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().zip(spec.colors) {
        let dir = rot * axis;
        let tip = Pos2::new(
            dir.x.mul_add(spec.scale, origin.x),
            dir.y.mul_add(-spec.scale, origin.y),
        );
        painter.line_segment([origin, tip], Stroke::new(spec.width, color));
    }
}

/// Paints both raw (`0.40` alpha, `1.2px`) and 1€-filtered (`0.96` alpha, `2.5px`) 3D pose triads.
pub(super) fn paint_dual_triads(
    painter: &egui::Painter,
    bounds: TriadBox,
    view: &CamdDebugView<'_>,
    frame: &PaintFrame<'_>,
) {
    let origin = view.landmarks_norm.get(1).map_or_else(
        || bounds.roi.center(),
        |&pt| map_norm_pt(bounds.crop, pt, view.meta.mirror_x),
    );
    let scale = (bounds.roi.width().min(bounds.roi.height()) * 0.28).clamp(24.0, 68.0);
    let p = &frame.styled.theme.palette;
    let raw_colors = [
        to_color32(ThemeColor::from_lab(p.gizmo_x), 0.40),
        to_color32(ThemeColor::from_lab(p.gizmo_y), 0.40),
        to_color32(ThemeColor::from_lab(p.gizmo_z), 0.40),
    ];
    let filt_colors = [
        to_color32(ThemeColor::from_lab(p.gizmo_x), 0.96),
        to_color32(ThemeColor::from_lab(p.gizmo_y), 0.96),
        to_color32(ThemeColor::from_lab(p.gizmo_z), 0.96),
    ];
    paint_euler_triad(
        painter,
        origin,
        view.meta.raw_euler_deg,
        TriadSpec {
            scale,
            width: 1.2,
            colors: raw_colors,
        },
    );
    paint_euler_triad(
        painter,
        origin,
        view.meta.filtered_euler_deg,
        TriadSpec {
            scale,
            width: 2.5,
            colors: filt_colors,
        },
    );
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Vec2};

    use super::{ANATOMICAL_CONTOURS, map_norm_pt};

    #[test]
    fn maps_mirrored_landmarks_and_validates_468_contour_indices() {
        let crop = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(200.0, 100.0));
        let mirrored = map_norm_pt(crop, [0.25, 0.5], true);
        let raw = map_norm_pt(crop, [0.25, 0.5], false);
        assert!((mirrored.x - 160.0).abs() < 1e-3 && (raw.x - 60.0).abs() < 1e-3);
        assert!((mirrored.y - 70.0).abs() < 1e-3);
        assert!(
            ANATOMICAL_CONTOURS
                .iter()
                .all(|c| c.iter().all(|&i| i < 468))
        );
    }
}
