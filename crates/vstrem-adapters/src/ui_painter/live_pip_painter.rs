//! Live Stream Picture-in-Picture (`PiP`) monitor painter (`AlphaCheckerboard` + Magenta `● LIVE`).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_layout::LivePiPMonitorFrame;
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::stage_viewport_painter::paint_checkerboard;

struct PipBadgeColors {
    bg: vstrem_tokens::LabColor,
    dot: vstrem_tokens::LabColor,
    ink: vstrem_tokens::LabColor,
}

const fn pip_badge_colors(active: bool, p: &vstrem_tokens::ThemePalette) -> PipBadgeColors {
    if active {
        PipBadgeColors {
            bg: p.tertiary_container,
            dot: p.tertiary,
            ink: p.on_tertiary_container,
        }
    } else {
        PipBadgeColors {
            bg: p.surface_container_high,
            dot: p.error,
            ink: p.on_surface_variant,
        }
    }
}

fn paint_pip_guides(painter: &egui::Painter, rect: Rect, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let cx = rect.center().x;
    let cy = rect.center().y;
    let grid = Stroke::new(
        1.0,
        to_color32(ThemeColor::from_lab(p.outline_variant), 0.38),
    );
    painter.line_segment(
        [
            Pos2::new(cx, rect.min.y + 12.0),
            Pos2::new(cx, rect.max.y - 12.0),
        ],
        grid,
    );
    painter.line_segment(
        [
            Pos2::new(rect.min.x + 12.0, cy),
            Pos2::new(rect.max.x - 12.0, cy),
        ],
        grid,
    );
    let sil = Stroke::new(1.5, to_color32(ThemeColor::from_lab(p.primary), 0.55));
    painter.circle_stroke(Pos2::new(cx, cy - 12.0), 16.0, sil);
    painter.rect_stroke(
        Rect::from_center_size(Pos2::new(cx, cy + 24.0), Vec2::new(56.0, 40.0)),
        CornerRadius {
            nw: 22,
            ne: 22,
            sw: 6,
            se: 6,
        },
        sil,
        StrokeKind::Inside,
    );
}

fn paint_live_pip_badges(
    painter: &egui::Painter,
    rect: Rect,
    pip: &LivePiPMonitorFrame,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let colors = pip_badge_colors(pip.active, p);
    let live_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + 10.0, rect.min.y + 10.0),
        Vec2::new(66.0, 22.0),
    );
    painter.rect_filled(
        live_rect,
        CornerRadius::same(11),
        to_color32(ThemeColor::from_lab(colors.bg), 0.96),
    );
    painter.circle_filled(
        Pos2::new(live_rect.min.x + 12.0, live_rect.center().y),
        4.0,
        to_color32(ThemeColor::from_lab(colors.dot), 1.0),
    );
    painter.text(
        Pos2::new(live_rect.min.x + 22.0, live_rect.center().y),
        Align2::LEFT_CENTER,
        "LIVE",
        FontId::monospace(10.5),
        to_color32(ThemeColor::from_lab(colors.ink), 1.0),
    );
    let fps_rect = Rect::from_min_size(
        Pos2::new(rect.max.x - 78.0, rect.min.y + 10.0),
        Vec2::new(68.0, 22.0),
    );
    painter.rect_filled(
        fps_rect,
        CornerRadius::same(11),
        to_color32(ThemeColor::from_lab(p.surface_container_highest), 0.94),
    );
    painter.text(
        fps_rect.center(),
        Align2::CENTER_CENTER,
        format!("{} FPS", pip.fps),
        FontId::monospace(10.5),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

/// Paints [`LivePiPMonitorFrame`] with alpha checkerboard, bust silhouette guide, and `● LIVE` / FPS badges.
pub fn paint_live_pip(
    painter: &egui::Painter,
    rect: Rect,
    pip: &LivePiPMonitorFrame,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    paint_checkerboard(painter, rect, frame);
    if let Some(tex_id) = frame.viewport_textures.live_pip {
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(tex_id, rect.shrink(2.0), uv, egui::Color32::WHITE);
    } else {
        paint_pip_guides(painter, rect, frame);
    }
    let border = Stroke::new(
        1.5,
        to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
    );
    painter.rect_stroke(rect, CornerRadius::same(20), border, StrokeKind::Inside);
    paint_live_pip_badges(painter, rect, pip, frame);
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Shape, Vec2};
    use vstrem_domain::PipAnchorCorner;
    use vstrem_ui_layout::{LayoutNode, LivePiPMonitorFrame, WidgetId};

    use super::paint_live_pip;
    use crate::ui_painter::events::run_headless_paint;

    #[test]
    fn paints_live_badge_and_fps_pill_over_checkerboard() -> Result<(), Box<dyn std::error::Error>>
    {
        let pip = LivePiPMonitorFrame {
            id: WidgetId(3020),
            anchor: PipAnchorCorner::BottomRight,
            fps: 120,
            active: true,
        };
        let node = LayoutNode::LivePiPMonitorFrame(pip);
        let shapes = run_headless_paint(&node, |painter, frame| {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(272.0, 153.0));
            paint_live_pip(painter, rect, &pip, frame);
        })?;
        assert_eq!(
            shapes
                .iter()
                .filter(|s| matches!(s, Shape::Text(_)))
                .count(),
            2
        );
        Ok(())
    }
}
