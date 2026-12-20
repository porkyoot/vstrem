//! 3D Orbital Trackball Direction Sphere painter (`WGSL` SDF + `Recursive Mono` Az/El pills).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_layout::OrbitalDirectionSphere;
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::sdf_callback::SdfPaintCallback;
use super::sdf_shaders::SdfShaderKind;

const fn mono_font(size: f32) -> FontId {
    FontId::monospace(size)
}

fn paint_angle_pill(painter: &egui::Painter, rect: Rect, text: &str, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    painter.rect(
        rect,
        CornerRadius::same(10),
        to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
        ),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        mono_font(11.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

/// Paints [`OrbitalDirectionSphere`] as a shaded 3D trackball SDF quad with optional `Az`/`El` pills.
pub fn paint_orbital_sphere(
    painter: &egui::Painter,
    rect: Rect,
    sphere: &OrbitalDirectionSphere,
    frame: &PaintFrame<'_>,
) {
    let compact = rect.height() < 110.0 || rect.width() < 110.0;
    let footer_h = if compact { 0.0 } else { 30.0 };
    let side = (rect.width() - 8.0)
        .min(rect.height() - footer_h - 4.0)
        .max(40.0);
    let sphere_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, side.mul_add(0.5, rect.min.y + 2.0)),
        Vec2::splat(side),
    );
    painter.add(
        SdfPaintCallback {
            kind: SdfShaderKind::OrbitalDirectionSphere,
        }
        .into_paint_callback(sphere_rect),
    );

    if compact {
        return;
    }

    let az_deg = sphere.direction.azimuth_rad.to_degrees();
    let el_deg = sphere.direction.elevation_rad.to_degrees();
    let pill_w = ((rect.width() - 12.0) * 0.5).clamp(64.0, 108.0);
    let pill_y = rect.max.y - 24.0;
    let gap = 6.0;
    let total_w = pill_w.mul_add(2.0, gap);
    let x0 = total_w.mul_add(-0.5, rect.center().x);
    let az_rect = Rect::from_min_size(Pos2::new(x0, pill_y), Vec2::new(pill_w, 22.0));
    let el_rect = Rect::from_min_size(
        Pos2::new(x0 + pill_w + gap, pill_y),
        Vec2::new(pill_w, 22.0),
    );
    paint_angle_pill(painter, az_rect, &format!("Az {az_deg:+.0}°"), frame);
    paint_angle_pill(painter, el_rect, &format!("El {el_deg:+.0}°"), frame);
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Shape, Vec2};
    use vstrem_domain::SphericalDirection;
    use vstrem_i18n::I18nKey;
    use vstrem_ui_layout::{InteractionState, LayoutNode, OrbitalDirectionSphere, WidgetId};

    use super::paint_orbital_sphere;
    use crate::ui_painter::events::run_headless_paint;

    #[test]
    fn orbital_sphere_renders_az_el_pills_in_standard_mode_only()
    -> Result<(), Box<dyn std::error::Error>> {
        let sphere = OrbitalDirectionSphere {
            id: WidgetId(3101),
            label: I18nKey::OrbitalSphereRole,
            direction: SphericalDirection {
                azimuth_rad: 0.78,
                elevation_rad: 0.52,
            },
            state: InteractionState::Resting,
        };
        let node = LayoutNode::OrbitalDirectionSphere(sphere);
        let full_shapes = run_headless_paint(&node, |painter, frame| {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(180.0, 196.0));
            paint_orbital_sphere(painter, rect, &sphere, frame);
        })?;
        let full_texts = full_shapes
            .iter()
            .filter(|s| matches!(s, Shape::Text(_)))
            .count();
        assert_eq!(full_texts, 2);

        let compact_shapes = run_headless_paint(&node, |painter, frame| {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(64.0, 64.0));
            paint_orbital_sphere(painter, rect, &sphere, frame);
        })?;
        let compact_texts = compact_shapes
            .iter()
            .filter(|s| matches!(s, Shape::Text(_)))
            .count();
        assert_eq!(compact_texts, 0);
        Ok(())
    }
}
