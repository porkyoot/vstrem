//! Alpha checkerboard, Cyan aspect-ratio brackets, and 3D overlay badge painter for [`StageViewportSlot`].

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_layout::{StageOverlayMode, StageViewportSlot};
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::stage_guides_painter::{
    GuideCtx, paint_ambiance_guides, paint_face_guides, paint_props_fx_guides,
};

pub fn paint_checkerboard(painter: &egui::Painter, rect: Rect, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let col_a = to_color32(ThemeColor::from_lab(p.surface_alpha_checker_a), 1.0);
    let col_b = to_color32(ThemeColor::from_lab(p.surface_alpha_checker_b), 1.0);
    painter.rect_filled(rect, CornerRadius::same(20), col_a);

    let tile = 20.0;
    let clipped = painter.with_clip_rect(rect);
    let cols = (rect.width() / tile).ceil().max(1.0);
    let rows = (rect.height() / tile).ceil().max(1.0);
    let max_c = vstrem_tokens::f32_to_usize_round_clamped(cols, 128).max(1);
    let max_r = vstrem_tokens::f32_to_usize_round_clamped(rows, 96).max(1);
    for r in 0..max_r {
        for c in 0..max_c {
            if (r + c) % 2 == 1 {
                let rx = f32::from(u16::try_from(c).unwrap_or(0)).mul_add(tile, rect.min.x);
                let ry = f32::from(u16::try_from(r).unwrap_or(0)).mul_add(tile, rect.min.y);
                let cell = Rect::from_min_size(Pos2::new(rx, ry), Vec2::splat(tile));
                clipped.rect_filled(cell, CornerRadius::ZERO, col_b);
            }
        }
    }
}

fn crop_rect_for_aspect(outer: Rect, aspect: f32) -> Rect {
    let safe_aspect = if aspect.is_finite() && aspect > 0.1 {
        aspect
    } else {
        16.0 / 9.0
    };
    let max_w = (outer.width() - 32.0).max(60.0);
    let max_h = (outer.height() - 48.0).max(60.0);
    let (w, h) = if max_w / max_h > safe_aspect {
        (max_h * safe_aspect, max_h)
    } else {
        (max_w, max_w / safe_aspect)
    };
    Rect::from_center_size(outer.center(), Vec2::new(w, h))
}

struct BracketCorner {
    pt: Pos2,
    dx: Vec2,
    dy: Vec2,
}

fn paint_cyan_brackets(painter: &egui::Painter, crop: Rect, stroke: Stroke) {
    let arm = 18.0;
    let corners = [
        BracketCorner {
            pt: crop.left_top(),
            dx: Vec2::new(arm, 0.0),
            dy: Vec2::new(0.0, arm),
        },
        BracketCorner {
            pt: crop.right_top(),
            dx: Vec2::new(-arm, 0.0),
            dy: Vec2::new(0.0, arm),
        },
        BracketCorner {
            pt: crop.left_bottom(),
            dx: Vec2::new(arm, 0.0),
            dy: Vec2::new(0.0, -arm),
        },
        BracketCorner {
            pt: crop.right_bottom(),
            dx: Vec2::new(-arm, 0.0),
            dy: Vec2::new(0.0, -arm),
        },
    ];
    for c in corners {
        painter.line_segment([c.pt, c.pt + c.dx], stroke);
        painter.line_segment([c.pt, c.pt + c.dy], stroke);
    }
}

fn paint_avatar_guides(ctx: &GuideCtx<'_>, mode: StageOverlayMode) {
    let c = ctx.crop.center();
    match mode {
        StageOverlayMode::DirectOnAir => {
            ctx.painter.circle_stroke(c, 26.0, ctx.cyan);
        }
        StageOverlayMode::TurntablePedestal => {
            ctx.painter
                .circle_stroke(Pos2::new(c.x, ctx.crop.max.y - 24.0), 42.0, ctx.cyan);
        }
        StageOverlayMode::XraySkeleton => {
            ctx.painter.line_segment(
                [Pos2::new(c.x, c.y - 36.0), Pos2::new(c.x, c.y + 36.0)],
                ctx.cyan,
            );
            ctx.painter.line_segment(
                [
                    Pos2::new(c.x - 28.0, c.y - 10.0),
                    Pos2::new(c.x + 28.0, c.y - 10.0),
                ],
                ctx.cyan,
            );
        }
        StageOverlayMode::SphericalBoneGizmo => {
            ctx.painter.circle_stroke(c, 34.0, ctx.cyan);
            ctx.painter
                .circle_stroke(Pos2::new(c.x + 18.0, c.y), 10.0, ctx.magenta);
        }
        StageOverlayMode::SpringBoneCapsules => {
            ctx.painter
                .circle_stroke(Pos2::new(c.x - 18.0, c.y), 14.0, ctx.cyan);
            ctx.painter
                .circle_stroke(Pos2::new(c.x + 18.0, c.y), 14.0, ctx.magenta);
        }
        _ => {}
    }
}

fn paint_overlay_guides(
    painter: &egui::Painter,
    crop: Rect,
    mode: StageOverlayMode,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let ctx = GuideCtx {
        painter,
        crop,
        cyan: Stroke::new(2.0, to_color32(ThemeColor::from_lab(p.primary), 0.85)),
        magenta: Stroke::new(2.0, to_color32(ThemeColor::from_lab(p.tertiary), 0.9)),
    };
    match mode {
        StageOverlayMode::DirectOnAir
        | StageOverlayMode::TurntablePedestal
        | StageOverlayMode::XraySkeleton
        | StageOverlayMode::SphericalBoneGizmo
        | StageOverlayMode::SpringBoneCapsules => paint_avatar_guides(&ctx, mode),
        StageOverlayMode::FaceCameraMesh
        | StageOverlayMode::FaceCloseUpGaze
        | StageOverlayMode::FaceTransitionPreview => paint_face_guides(&ctx, mode),
        StageOverlayMode::WindStreamlines
        | StageOverlayMode::CielabLightRay
        | StageOverlayMode::MToonRimPreview => paint_ambiance_guides(&ctx, mode),
        StageOverlayMode::PropBoneGizmo | StageOverlayMode::ParticleEmitterVolume => {
            paint_props_fx_guides(&ctx, mode);
        }
    }
}

/// Paints [`StageViewportSlot`] with alpha checkerboard, Cyan aspect brackets, and 3D overlay badge.
pub fn paint_stage_viewport_slot(
    painter: &egui::Painter,
    rect: Rect,
    slot: &StageViewportSlot,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    paint_checkerboard(painter, rect, frame);
    let border = Stroke::new(
        1.0,
        to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
    );
    painter.rect_stroke(rect, CornerRadius::same(20), border, StrokeKind::Inside);

    let crop = crop_rect_for_aspect(rect, slot.aspect_ratio);
    if let Some(tex_id) = frame.viewport_textures.main {
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(tex_id, crop, uv, egui::Color32::WHITE);
    }
    let cyan_stroke = Stroke::new(2.5, to_color32(ThemeColor::from_lab(p.primary), 1.0));
    paint_cyan_brackets(painter, crop, cyan_stroke);
    paint_overlay_guides(painter, crop, slot.overlay_mode, frame);

    let badge_w = (crop.width() - 24.0).clamp(160.0, 290.0);
    let badge = Rect::from_center_size(
        Pos2::new(crop.center().x, crop.min.y + 20.0),
        Vec2::new(badge_w, 26.0),
    );
    painter.rect_filled(
        badge,
        CornerRadius::same(13),
        to_color32(ThemeColor::from_lab(p.surface_container_highest), 0.92),
    );
    painter.text(
        badge.center(),
        Align2::CENTER_CENTER,
        frame.localizer.get(slot.overlay_mode.label()),
        FontId::monospace(10.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Vec2};

    use super::crop_rect_for_aspect;

    #[test]
    fn crop_rect_preserves_aspect_ratio_and_sanitizes_bad_inputs() {
        let outer = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        let wide = crop_rect_for_aspect(outer, 16.0 / 9.0);
        assert!((wide.width() / wide.height() - 16.0 / 9.0).abs() < 1e-3);
        let fallback = crop_rect_for_aspect(outer, f32::NAN);
        assert!((fallback.width() / fallback.height() - 16.0 / 9.0).abs() < 1e-3);
    }
}
