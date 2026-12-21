//! Real-time `screen-06` webcam video, `FaceRoi`, 468-point face mesh, dual 3D pose axes,
//! and `Recursive Mono` telemetry pill painter (strictly CIELAB palette tokens, zero layout panels).

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::{CamdDebugOverlay, CamdDebugView, PaintFrame};
use super::face_mesh_contours::{ANATOMICAL_CONTOURS, TriadBox, map_norm_pt, paint_dual_triads};
use super::stage_guides_painter::{GuideCtx, paint_face_guides};

struct RoiCorner {
    pt: Pos2,
    dx: Vec2,
    dy: Vec2,
}

fn roi_rect_in_crop(crop: Rect, roi_norm: [f32; 4], mirror_x: bool) -> Rect {
    let w = roi_norm[2].clamp(0.0, 1.0);
    let h = roi_norm[3].clamp(0.0, 1.0);
    let x = if mirror_x {
        (1.0 - (roi_norm[0] + w)).clamp(0.0, 1.0)
    } else {
        roi_norm[0].clamp(0.0, 1.0)
    };
    let y = roi_norm[1].clamp(0.0, 1.0);
    Rect::from_min_size(
        Pos2::new(
            crop.width().mul_add(x, crop.min.x),
            crop.height().mul_add(y, crop.min.y),
        ),
        Vec2::new(crop.width() * w, crop.height() * h),
    )
}

fn paint_roi_box(painter: &egui::Painter, roi: Rect, yellow: Color32) {
    painter.rect_stroke(
        roi,
        CornerRadius::ZERO,
        Stroke::new(1.5, yellow),
        StrokeKind::Inside,
    );
    let arm = (roi.width().min(roi.height()) * 0.14).clamp(6.0, 16.0);
    let thick = Stroke::new(2.5, yellow);
    let corners = [
        RoiCorner {
            pt: roi.left_top(),
            dx: Vec2::new(arm, 0.0),
            dy: Vec2::new(0.0, arm),
        },
        RoiCorner {
            pt: roi.right_top(),
            dx: Vec2::new(-arm, 0.0),
            dy: Vec2::new(0.0, arm),
        },
        RoiCorner {
            pt: roi.left_bottom(),
            dx: Vec2::new(arm, 0.0),
            dy: Vec2::new(0.0, -arm),
        },
        RoiCorner {
            pt: roi.right_bottom(),
            dx: Vec2::new(-arm, 0.0),
            dy: Vec2::new(0.0, -arm),
        },
    ];
    for corner in corners {
        painter.line_segment([corner.pt, corner.pt + corner.dx], thick);
        painter.line_segment([corner.pt, corner.pt + corner.dy], thick);
    }
}

fn paint_face_mesh_contours(
    painter: &egui::Painter,
    crop: Rect,
    view: &CamdDebugView<'_>,
    mesh_color: Color32,
) {
    let contour_stroke = Stroke::new(1.4, mesh_color);
    let mirror = view.meta.mirror_x;
    for contour in ANATOMICAL_CONTOURS {
        for pair in contour.windows(2) {
            if let (Some(&a), Some(&b)) = (
                view.landmarks_norm.get(pair[0]),
                view.landmarks_norm.get(pair[1]),
            ) {
                painter.line_segment(
                    [map_norm_pt(crop, a, mirror), map_norm_pt(crop, b, mirror)],
                    contour_stroke,
                );
            }
        }
    }
    let dot_color = mesh_color.gamma_multiply(0.82);
    for &pt in view.landmarks_norm {
        painter.circle_filled(map_norm_pt(crop, pt, mirror), 1.5, dot_color);
    }
}

fn paint_bottom_pill(painter: &egui::Painter, crop: Rect, text: &str, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let pill_w = (crop.width() - 32.0).clamp(220.0, 620.0);
    let pill = Rect::from_center_size(
        Pos2::new(crop.center().x, crop.max.y - 24.0),
        Vec2::new(pill_w, 28.0),
    );
    painter.rect_filled(
        pill,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.surface_container_highest), 0.92),
    );
    painter.text(
        pill.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::monospace(11.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

fn format_telemetry_pill(meta: &vstrem_ipc::CamdDebugMeta) -> String {
    let roi_px = vstrem_tokens::f32_to_u32_round_clamped(
        meta.roi_norm[2].clamp(0.0, 1.0)
            * f32::from(u16::try_from(meta.frame_w).unwrap_or(u16::MAX)),
        meta.frame_w,
    );
    let [yaw, pitch, roll] = meta.filtered_euler_deg;
    let status = if meta.face_tracked {
        "TRACKED".to_owned()
    } else {
        format!("HOLD({})", meta.hold_frames)
    };
    format!(
        "{status} | conf {:.2} | ROI {roi_px}px | Yaw {yaw:+.0}° Pitch {pitch:+.0}° Roll {roll:+.0}° | {:.1}ms",
        meta.confidence, meta.infer_ms
    )
}

/// Paints the live `screen-06` webcam debug feed (video + `FaceRoi` + 468 mesh + dual 3D axes + pill)
/// or a clean non-blocking waiting state when `vstrem-camd` is not connected.
pub fn paint_camd_debug_overlay(
    painter: &egui::Painter,
    crop: Rect,
    overlay: CamdDebugOverlay<'_>,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    match overlay {
        CamdDebugOverlay::Live(view) => {
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.image(view.texture, crop, uv, Color32::WHITE);
            let roi = roi_rect_in_crop(crop, view.meta.roi_norm, view.meta.mirror_x);
            paint_roi_box(
                painter,
                roi,
                to_color32(ThemeColor::from_lab(p.warning), 1.0),
            );
            let mesh_lab = if view.meta.face_tracked {
                p.secondary
            } else {
                p.error
            };
            paint_face_mesh_contours(
                painter,
                crop,
                &view,
                to_color32(ThemeColor::from_lab(mesh_lab), 0.92),
            );
            paint_dual_triads(painter, TriadBox { crop, roi }, &view, frame);
            paint_bottom_pill(painter, crop, &format_telemetry_pill(view.meta), frame);
        }
        CamdDebugOverlay::Waiting { socket_path } => {
            let g = GuideCtx {
                painter,
                crop,
                cyan: Stroke::new(2.0, to_color32(ThemeColor::from_lab(p.primary), 0.85)),
                magenta: Stroke::new(2.0, to_color32(ThemeColor::from_lab(p.tertiary), 0.9)),
            };
            paint_face_guides(&g, vstrem_ui_layout::StageOverlayMode::FaceCameraMesh);
            paint_bottom_pill(
                painter,
                crop,
                &format!("CAMD WAITING | {socket_path}"),
                frame,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_telemetry_pill;

    #[test]
    fn formats_tracked_and_hold_telemetry_pills() {
        let mut meta = vstrem_ipc::CamdDebugMeta {
            seq: 1,
            frame_w: 640,
            frame_h: 480,
            thumb_w: 320,
            thumb_h: 240,
            confidence: 0.94,
            face_tracked: true,
            hold_frames: 0,
            capture_ms: 1.0,
            infer_ms: 4.2,
            roi_norm: [0.25, 0.2, 0.33, 0.5],
            raw_euler_deg: [6.0, -3.0, 1.0],
            filtered_euler_deg: [4.0, -2.0, 1.0],
            jaw_open: 0.4,
            blink_lr: [0.0, 0.0],
            mirror_x: true,
        };
        assert!(format_telemetry_pill(&meta).contains("TRACKED | conf 0.94"));
        meta.face_tracked = false;
        meta.hold_frames = 3;
        assert!(format_telemetry_pill(&meta).contains("HOLD(3)"));
    }
}
