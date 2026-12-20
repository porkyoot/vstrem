//! 3D overlay guide painters for Face, Ambiance, and Props & FX stages.

use egui::{Pos2, Rect, Stroke};
use vstrem_ui_layout::StageOverlayMode;

/// Paints a 9-cell (3x3) rule-of-thirds grid strictly masked inside `corner_radius`.
pub fn paint_rule_of_thirds_grid(
    painter: &egui::Painter,
    rect: Rect,
    stroke: Stroke,
    corner_radius: f32,
) {
    let r = corner_radius
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5)
        .max(0.0);
    let corner_inset = |d_edge: f32| -> f32 {
        if d_edge < r {
            let gap = r - d_edge.max(0.0);
            r - r.mul_add(r, -(gap * gap)).max(0.0).sqrt()
        } else {
            0.0
        }
    };
    for k in [1.0_f32 / 3.0, 2.0_f32 / 3.0] {
        let x = rect.width().mul_add(k, rect.min.x);
        let dx = (x - rect.min.x).min(rect.max.x - x);
        let iy = corner_inset(dx) + 1.0;
        painter.line_segment(
            [Pos2::new(x, rect.min.y + iy), Pos2::new(x, rect.max.y - iy)],
            stroke,
        );
        let y = rect.height().mul_add(k, rect.min.y);
        let dy = (y - rect.min.y).min(rect.max.y - y);
        let ix = corner_inset(dy) + 1.0;
        painter.line_segment(
            [Pos2::new(rect.min.x + ix, y), Pos2::new(rect.max.x - ix, y)],
            stroke,
        );
    }
}

/// Shared stroke and crop geometry for 3D stage overlay guides.
pub struct GuideCtx<'a> {
    pub painter: &'a egui::Painter,
    pub crop: Rect,
    pub cyan: Stroke,
    pub magenta: Stroke,
}

/// Paints Face tracking mesh, gaze reticle, and expression transition guides (`screen-06`..`08`).
pub fn paint_face_guides(ctx: &GuideCtx<'_>, mode: StageOverlayMode) {
    let c = ctx.crop.center();
    match mode {
        StageOverlayMode::FaceCameraMesh => {
            ctx.painter.circle_stroke(c, 32.0, ctx.cyan);
            ctx.painter.line_segment(
                [
                    Pos2::new(c.x - 16.0, c.y - 8.0),
                    Pos2::new(c.x + 16.0, c.y - 8.0),
                ],
                ctx.magenta,
            );
            ctx.painter.line_segment(
                [Pos2::new(c.x, c.y - 26.0), Pos2::new(c.x, c.y + 26.0)],
                ctx.cyan,
            );
        }
        StageOverlayMode::FaceCloseUpGaze => {
            ctx.painter
                .circle_stroke(Pos2::new(c.x - 20.0, c.y), 10.0, ctx.cyan);
            ctx.painter
                .circle_stroke(Pos2::new(c.x + 20.0, c.y), 10.0, ctx.cyan);
            ctx.painter.circle_stroke(c, 6.0, ctx.magenta);
        }
        StageOverlayMode::FaceTransitionPreview => {
            ctx.painter.circle_stroke(c, 22.0, ctx.cyan);
            ctx.painter.circle_stroke(c, 34.0, ctx.magenta);
        }
        _ => {}
    }
}

/// Paints Ambiance wind streamlines, CIELAB light ray, and `MToon` rim guides (`screen-09`..`11`).
pub fn paint_ambiance_guides(ctx: &GuideCtx<'_>, mode: StageOverlayMode) {
    let c = ctx.crop.center();
    match mode {
        StageOverlayMode::WindStreamlines => {
            for dy in [-18.0_f32, 0.0, 18.0] {
                ctx.painter.line_segment(
                    [
                        Pos2::new(c.x - 42.0, c.y + dy),
                        Pos2::new(c.x + 42.0, c.y + dy - 6.0),
                    ],
                    ctx.cyan,
                );
            }
        }
        StageOverlayMode::CielabLightRay => {
            ctx.painter
                .line_segment([Pos2::new(c.x - 36.0, c.y - 32.0), c], ctx.magenta);
            ctx.painter.circle_stroke(c, 24.0, ctx.cyan);
        }
        StageOverlayMode::MToonRimPreview => {
            ctx.painter.circle_stroke(c, 30.0, ctx.cyan);
            ctx.painter
                .circle_stroke(Pos2::new(c.x + 4.0, c.y), 30.0, ctx.magenta);
        }
        _ => {}
    }
}

/// Paints Props bone gizmo and particle emitter wireframe volume guides (`screen-12`..`13`).
pub fn paint_props_fx_guides(ctx: &GuideCtx<'_>, mode: StageOverlayMode) {
    let c = ctx.crop.center();
    match mode {
        StageOverlayMode::PropBoneGizmo => {
            ctx.painter.circle_stroke(c, 16.0, ctx.magenta);
            ctx.painter
                .line_segment([c, Pos2::new(c.x + 36.0, c.y)], ctx.cyan);
            ctx.painter
                .line_segment([c, Pos2::new(c.x, c.y - 36.0)], ctx.magenta);
        }
        StageOverlayMode::ParticleEmitterVolume => {
            let top_l = Pos2::new(c.x - 28.0, c.y - 28.0);
            let top_r = Pos2::new(c.x + 28.0, c.y - 28.0);
            let tip = Pos2::new(c.x, c.y + 30.0);
            ctx.painter.line_segment([top_l, top_r], ctx.cyan);
            ctx.painter.line_segment([top_l, tip], ctx.cyan);
            ctx.painter.line_segment([top_r, tip], ctx.cyan);
            ctx.painter
                .circle_stroke(Pos2::new(c.x, c.y - 10.0), 8.0, ctx.magenta);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, Rect, Stroke, Vec2};
    use vstrem_ui_layout::StageOverlayMode;

    use super::{GuideCtx, paint_ambiance_guides, paint_face_guides, paint_props_fx_guides};

    #[test]
    fn guide_painters_render_without_panic() {
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let g = GuideCtx {
                painter: ui.painter(),
                crop: Rect::from_min_size(Pos2::ZERO, Vec2::new(200.0, 120.0)),
                cyan: Stroke::NONE,
                magenta: Stroke::NONE,
            };
            paint_face_guides(&g, StageOverlayMode::FaceCameraMesh);
            paint_ambiance_guides(&g, StageOverlayMode::WindStreamlines);
            paint_props_fx_guides(&g, StageOverlayMode::ParticleEmitterVolume);
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
    }
}
