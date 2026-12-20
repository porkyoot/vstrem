//! M3 Spring & Speed Curve Editor painter driven directly by `vstrem_core::spring_response`.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_core::spring_response::sample_step_curve;
use vstrem_ui_layout::SpringSpeedCurveEditor;
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;

const VALUE_MIN: f32 = -0.08;
const VALUE_MAX: f32 = 1.35;
const CURVE_DURATION_S: f32 = 0.72;
const SAMPLE_COUNT: usize = 72;

const fn mono_font(size: f32) -> FontId {
    FontId::monospace(size)
}

fn value_to_y(plot: Rect, value: f32) -> f32 {
    let norm = ((value - VALUE_MIN) / (VALUE_MAX - VALUE_MIN)).clamp(0.0, 1.0);
    // Rising Y axis: v = VALUE_MIN at bottom, v = VALUE_MAX at top.
    norm.mul_add(-plot.height(), plot.max.y)
}

fn paint_grid_and_asymptote(painter: &egui::Painter, plot: Rect, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let grid = Stroke::new(
        1.0,
        to_color32(ThemeColor::from_lab(p.surface_container_high), 0.85),
    );
    for i in 1..4 {
        let fx = f32::from(u8::try_from(i).unwrap_or(1)) * 0.25;
        let x = plot.width().mul_add(fx, plot.min.x);
        painter.line_segment([Pos2::new(x, plot.min.y), Pos2::new(x, plot.max.y)], grid);
    }
    for v in [0.0_f32, 0.5, 1.0] {
        let y = value_to_y(plot, v);
        if (v - 1.0).abs() > 0.01 {
            painter.line_segment([Pos2::new(plot.min.x, y), Pos2::new(plot.max.x, y)], grid);
        }
    }
    // Dashed target asymptote at v = 1.0 (~24.5% below top edge for overshoot headroom).
    let y_target = value_to_y(plot, 1.0);
    let dash_stroke = Stroke::new(1.5, to_color32(ThemeColor::from_lab(p.outline), 0.85));
    let dash_count = vstrem_tokens::f32_to_usize_round_clamped((plot.width() / 14.0).ceil(), 128);
    for i in 0..dash_count {
        let x = f32::from(u16::try_from(i).unwrap_or(0)).mul_add(14.0, plot.min.x);
        if x >= plot.max.x {
            break;
        }
        let x_end = (x + 8.0).min(plot.max.x);
        painter.line_segment(
            [Pos2::new(x, y_target), Pos2::new(x_end, y_target)],
            dash_stroke,
        );
    }
    painter.text(
        Pos2::new(plot.max.x - 4.0, y_target - 8.0),
        Align2::RIGHT_CENTER,
        "1.0",
        mono_font(10.0),
        to_color32(ThemeColor::from_lab(p.on_surface_variant), 1.0),
    );
}

fn paint_vr_handle(painter: &egui::Painter, center: Pos2, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let magenta = to_color32(ThemeColor::from_lab(p.tertiary), 1.0);
    let halo = Stroke::new(1.5, to_color32(ThemeColor::from_lab(p.tertiary), 0.28));
    // Subtle 56x56 VR hit-box ring + crisp Magenta handle.
    painter.circle_stroke(center, 22.0, halo);
    painter.circle(
        center,
        7.5,
        magenta,
        Stroke::new(2.0, to_color32(ThemeColor::from_lab(p.on_surface), 1.0)),
    );
}

struct CurveGeometry {
    pts: Vec<Pos2>,
    attack_pt: Pos2,
    peak_pt: Pos2,
}

fn sample_curve_geometry(plot: Rect, editor: &SpringSpeedCurveEditor) -> CurveGeometry {
    let mut samples = [0.0_f32; SAMPLE_COUNT];
    sample_step_curve(
        editor.spring.stiffness,
        editor.spring.damping_ratio,
        CURVE_DURATION_S,
        &mut samples,
    );
    let denom = f32::from(u16::try_from(SAMPLE_COUNT.saturating_sub(1)).unwrap_or(1));
    let mut pts = Vec::with_capacity(SAMPLE_COUNT);
    let mut peak_pt = Pos2::new(plot.min.x, value_to_y(plot, 0.0));
    let mut peak_val = f32::NEG_INFINITY;
    for (idx, &v) in samples.iter().enumerate() {
        let fx = f32::from(u16::try_from(idx).unwrap_or(0)) / denom;
        let pt = Pos2::new(plot.width().mul_add(fx, plot.min.x), value_to_y(plot, v));
        if v > peak_val {
            peak_val = v;
            peak_pt = pt;
        }
        pts.push(pt);
    }
    let attack_pt = Pos2::new(
        plot.width().mul_add(0.14, plot.min.x),
        value_to_y(plot, samples[10]),
    );
    CurveGeometry {
        pts,
        attack_pt,
        peak_pt,
    }
}

/// Paints [`SpringSpeedCurveEditor`] on `Base03` using `vstrem_core::spring_response`.
pub fn paint_spring_curve_editor(
    painter: &egui::Painter,
    rect: Rect,
    editor: &SpringSpeedCurveEditor,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    painter.rect(
        rect,
        CornerRadius::same(20),
        to_color32(ThemeColor::from_lab(p.surface), 1.0),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
        ),
        StrokeKind::Inside,
    );
    let plot = rect.shrink2(Vec2::new(18.0, 22.0));
    paint_grid_and_asymptote(painter, plot, frame);

    let geom = sample_curve_geometry(plot, editor);
    let cyan = Stroke::new(3.0, to_color32(ThemeColor::from_lab(p.primary), 1.0));
    painter.add(egui::Shape::line(geom.pts, cyan));
    paint_vr_handle(painter, geom.attack_pt, frame);
    paint_vr_handle(painter, geom.peak_pt, frame);

    let meta = format!(
        "k={:.0}  d={:.2}",
        editor.spring.stiffness, editor.spring.damping_ratio
    );
    painter.text(
        Pos2::new(plot.min.x + 2.0, rect.max.y - 11.0),
        Align2::LEFT_CENTER,
        meta,
        mono_font(10.5),
        to_color32(ThemeColor::from_lab(p.on_surface_variant), 1.0),
    );
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Shape, Vec2};
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::SpringSpec;
    use vstrem_ui_layout::{InteractionState, LayoutNode, SpringSpeedCurveEditor, WidgetId};

    use super::{paint_spring_curve_editor, value_to_y};
    use crate::ui_painter::events::run_headless_paint;

    #[test]
    fn spring_curve_maps_y_upward_and_draws_polyline_and_handles()
    -> Result<(), Box<dyn std::error::Error>> {
        let plot = Rect::from_min_size(Pos2::ZERO, Vec2::new(360.0, 180.0));
        assert!(
            value_to_y(plot, 1.0) < value_to_y(plot, 0.0),
            "target 1.0 must sit above baseline 0.0"
        );
        let editor = SpringSpeedCurveEditor {
            id: WidgetId(3103),
            label: I18nKey::SpringCurveGraphRole,
            spring: SpringSpec {
                stiffness: 320.0,
                damping_ratio: 0.76,
                allow_overshoot: true,
            },
            state: InteractionState::Resting,
        };
        let node = LayoutNode::SpringSpeedCurveEditor(editor);
        let shapes = run_headless_paint(&node, |painter, frame| {
            paint_spring_curve_editor(painter, plot, &editor, frame);
        })?;
        assert!(shapes.iter().any(|s| matches!(s, Shape::Path(_))));
        assert!(
            shapes
                .iter()
                .filter(|s| matches!(s, Shape::Circle(_)))
                .count()
                >= 4
        );
        Ok(())
    }
}
