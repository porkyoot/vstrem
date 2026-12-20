//! 3D Orbital Trackball Direction Sphere painter (`WGSL` SDF + concentric rotary ring + `Az`/`El` pills).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, Vec2};
use vstrem_domain::UnitFloat;
use vstrem_ui_layout::{OrbitalDirectionSphere, OrbitalSphereVariant};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::sdf_callback::SdfPaintCallback;
use super::sdf_shaders::SdfShaderKind;

const ROTARY_START_RAD: f32 = 3.0 * core::f32::consts::FRAC_PI_4;
const ROTARY_SWEEP_RAD: f32 = 1.5 * core::f32::consts::PI;
const ROTARY_TAU: f32 = core::f32::consts::TAU;
const ROTARY_SEGMENTS: usize = 28;

const fn mono_font(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Pure hit-testing geometry for [`OrbitalDirectionSphere`] when `rotary_value` is present.
///
/// Returns `Some(normalized_value)` in `[0.0, 1.0]` when `pos` falls in the outer concentric
/// rotary ring zone, or `None` when `pos` is inside the central 3D trackball disc.
#[must_use]
pub fn orbital_rotary_hit_value(rect: Rect, pos: Pos2) -> Option<f32> {
    let side = rect.width().min(rect.height());
    if side <= 1.0 {
        return None;
    }
    let delta = pos - rect.center();
    let inner_r = side * 0.30;
    if delta.length() <= inner_r {
        return None;
    }
    let angle = delta.y.atan2(delta.x);
    let rel = (angle - ROTARY_START_RAD).rem_euclid(ROTARY_TAU);
    if rel <= ROTARY_SWEEP_RAD {
        return Some((rel / ROTARY_SWEEP_RAD).clamp(0.0, 1.0));
    }
    let dead_mid = (ROTARY_TAU - ROTARY_SWEEP_RAD).mul_add(0.5, ROTARY_SWEEP_RAD);
    Some(if rel < dead_mid { 1.0 } else { 0.0 })
}

fn arc_points(center: Pos2, radius: f32, end_fraction: f32) -> Vec<Pos2> {
    let frac = end_fraction.clamp(0.0, 1.0);
    let steps = vstrem_tokens::f32_to_usize_round_clamped(
        frac * f32::from(u8::try_from(ROTARY_SEGMENTS).unwrap_or(28)),
        ROTARY_SEGMENTS,
    )
    .max(1);
    let denom = f32::from(u8::try_from(steps).unwrap_or(1));
    (0..=steps)
        .map(|i| {
            let t = (f32::from(u8::try_from(i).unwrap_or(0)) / denom) * frac;
            let a = ROTARY_SWEEP_RAD.mul_add(t, ROTARY_START_RAD);
            Pos2::new(
                radius.mul_add(a.cos(), center.x),
                radius.mul_add(a.sin(), center.y),
            )
        })
        .collect()
}

fn paint_rotary_ring(painter: &egui::Painter, rect: Rect, val: UnitFloat, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let side = rect.width().min(rect.height());
    let center = rect.center();
    let ring_r = (side * 0.415).max(10.0);
    let track_col = to_color32(ThemeColor::from_lab(p.outline_variant), 0.75);
    let active_col = to_color32(ThemeColor::from_lab(p.primary), 1.0);
    let track_pts = arc_points(center, ring_r, 1.0);
    painter.add(Shape::line(track_pts, Stroke::new(3.5, track_col)));
    if val.get() > 0.005 {
        let active_pts = arc_points(center, ring_r, val.get());
        painter.add(Shape::line(active_pts, Stroke::new(3.8, active_col)));
    }
    let tip_angle = ROTARY_SWEEP_RAD.mul_add(val.get(), ROTARY_START_RAD);
    let thumb = Pos2::new(
        ring_r.mul_add(tip_angle.cos(), center.x),
        ring_r.mul_add(tip_angle.sin(), center.y),
    );
    painter.circle(
        thumb,
        4.0,
        active_col,
        Stroke::new(1.4, to_color32(ThemeColor::from_lab(p.surface), 1.0)),
    );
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
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        mono_font(11.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

fn paint_mini_icon(
    painter: &egui::Painter,
    rect: Rect,
    sphere: &OrbitalDirectionSphere,
    frame: &PaintFrame<'_>,
) {
    let Some(icon) = sphere.icon else {
        return;
    };
    let has_rotary = sphere.rotary_value.is_some();
    let p = &frame.styled.theme.palette;
    let center = if has_rotary {
        Pos2::new(rect.center().x, rect.max.y - 8.5)
    } else {
        Pos2::new(rect.max.x - 11.0, rect.max.y - 11.0)
    };
    let r = if has_rotary { 7.5 } else { 9.5 };
    painter.circle(
        center,
        r,
        to_color32(ThemeColor::from_lab(p.surface_container), 0.94),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 0.9),
        ),
    );
    draw_vector_icon(
        painter,
        center,
        icon,
        to_color32(ThemeColor::from_lab(p.on_surface_variant), 1.0),
    );
}

/// Paints [`OrbitalDirectionSphere`] as a shaded 3D trackball SDF quad with optional rotary ring & `Az`/`El` pills.
pub fn paint_orbital_sphere(
    painter: &egui::Painter,
    rect: Rect,
    sphere: &OrbitalDirectionSphere,
    frame: &PaintFrame<'_>,
) {
    let mini = sphere.variant == OrbitalSphereVariant::Mini
        || rect.height() < 110.0
        || rect.width() < 110.0;
    let sphere_rect = if mini {
        let base_side = rect.width().min(rect.height());
        let side = if sphere.rotary_value.is_some() {
            base_side * 0.64
        } else {
            base_side
        };
        Rect::from_center_size(rect.center(), Vec2::splat(side))
    } else {
        let side = (rect.width() - 8.0).min(rect.height() - 34.0).max(40.0);
        Rect::from_center_size(
            Pos2::new(rect.center().x, side.mul_add(0.5, rect.min.y + 2.0)),
            Vec2::splat(side),
        )
    };
    painter.add(
        SdfPaintCallback::for_widget(SdfShaderKind::OrbitalDirectionSphere, sphere.id)
            .into_paint_callback(sphere_rect),
    );
    if let Some(rotary) = sphere.rotary_value {
        paint_rotary_ring(painter, rect, rotary, frame);
    }
    if mini {
        paint_mini_icon(painter, rect, sphere, frame);
        return;
    }

    let az_deg = sphere.direction.azimuth_rad.to_degrees();
    let el_deg = sphere.direction.elevation_rad.to_degrees();
    let pill_w = ((rect.width() - 12.0) * 0.5).clamp(64.0, 108.0);
    let pill_y = rect.max.y - 24.0;
    let gap = 6.0;
    let x0 = pill_w.mul_add(2.0, gap).mul_add(-0.5, rect.center().x);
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
    use vstrem_domain::{SphericalDirection, UnitFloat};
    use vstrem_i18n::I18nKey;
    use vstrem_ui_layout::{InteractionState, LayoutNode, OrbitalDirectionSphere, WidgetId};

    use super::{OrbitalSphereVariant, orbital_rotary_hit_value, paint_orbital_sphere};
    use crate::ui_painter::events::run_headless_paint;

    #[test]
    fn orbital_sphere_renders_az_el_pills_and_rotary_ring_geometry()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut sphere = OrbitalDirectionSphere {
            id: WidgetId(3101),
            label: I18nKey::OrbitalSphereRole,
            direction: SphericalDirection::new(0.78, 0.52),
            variant: OrbitalSphereVariant::Full,
            icon: None,
            rotary_value: None,
            state: InteractionState::Resting,
        };
        let full_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(180.0, 196.0));
        let full_node = LayoutNode::OrbitalDirectionSphere(sphere);
        let full_shapes = run_headless_paint(&full_node, |p, f| {
            paint_orbital_sphere(p, full_rect, &sphere, f);
        })?;
        let text_n = full_shapes
            .iter()
            .filter(|s| matches!(s, Shape::Text(_)))
            .count();
        assert_eq!(text_n, 2);

        let r80 = Rect::from_min_size(Pos2::ZERO, Vec2::new(80.0, 80.0));
        assert_eq!(orbital_rotary_hit_value(r80, Pos2::new(40.0, 40.0)), None);
        assert!(
            (orbital_rotary_hit_value(r80, Pos2::new(40.0, 4.0)).unwrap_or(-1.0) - 0.5).abs()
                < 0.05
        );

        sphere.variant = OrbitalSphereVariant::Mini;
        sphere.rotary_value = Some(UnitFloat::clamped(0.65));
        let mini_node = LayoutNode::OrbitalDirectionSphere(sphere);
        let rotary_shapes = run_headless_paint(&mini_node, |p, f| {
            paint_orbital_sphere(p, r80, &sphere, f);
        })?;
        assert!(rotary_shapes.iter().any(|s| matches!(s, Shape::Path(_))));
        Ok(())
    }
}
