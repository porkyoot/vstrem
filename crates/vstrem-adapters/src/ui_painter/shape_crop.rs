//! Material Design 3 Expressive 35-shape polygon crop & tonal mesh renderer.

use egui::epaint::{Mesh, PathShape, Vertex};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, TextureId};
use vstrem_ui_layout::{MaterialShape, sample_material_shape};
use vstrem_ui_theme::ResolvedWidgetStyle;

use super::atom_icons::draw_focus_halo;
use super::box_painter::to_color32;

fn map_to_rect(pts: &[[f32; 2]], inner: Rect) -> Vec<Pos2> {
    pts.iter()
        .map(|&[u, v]| {
            Pos2::new(
                inner.width().mul_add(u, inner.min.x),
                inner.height().mul_add(v, inner.min.y),
            )
        })
        .collect()
}

fn build_shape_mesh(screen_pts: &[Pos2], center: Pos2, fill: Color32, tint: Color32) -> Mesh {
    let mut mesh = Mesh::with_texture(TextureId::default());
    let n = screen_pts.len();
    if n < 3 {
        return mesh;
    }
    mesh.vertices.push(Vertex {
        pos: center,
        uv: Pos2::ZERO,
        color: tint,
    });
    for &pos in screen_pts {
        mesh.vertices.push(Vertex {
            pos,
            uv: Pos2::ZERO,
            color: fill,
        });
    }
    let count = u32::try_from(n).unwrap_or(0);
    for i in 0..count {
        let next = (i + 1) % count;
        mesh.indices.extend_from_slice(&[0, 1 + i, 1 + next]);
    }
    mesh
}

/// Paints a cropped Material 3 Expressive [`MaterialShape`] silhouette with tonal mesh fill and stroke.
pub fn paint_shape_crop(
    painter: &egui::Painter,
    rect: Rect,
    shape: MaterialShape,
    style: &ResolvedWidgetStyle,
) {
    let poly = sample_material_shape(shape);
    if poly.len() < 3 {
        return;
    }
    let side = (rect.width() - 12.0).min(rect.height() - 22.0).max(24.0);
    let inner = Rect::from_center_size(
        Pos2::new(rect.center().x, side.mul_add(0.5, rect.min.y + 6.0)),
        egui::Vec2::splat(side),
    );
    let screen_pts = map_to_rect(&poly, inner);
    let fill = to_color32(style.background, style.opacity);
    let tint = to_color32(
        style.focus_halo.map_or(style.background, |h| h.color),
        (style.opacity * 0.85).clamp(0.0, 1.0),
    );
    let mesh = build_shape_mesh(&screen_pts, inner.center(), fill, tint);
    painter.add(egui::Shape::mesh(mesh));

    let border_col = style.focus_halo.map_or_else(
        || {
            style
                .border
                .map_or(Color32::TRANSPARENT, |b| to_color32(b, style.opacity))
        },
        |h| to_color32(h.color, 1.0),
    );
    let stroke_w = if style.focus_halo.is_some() { 2.0 } else { 1.2 };
    painter.add(egui::Shape::Path(PathShape::closed_line(
        screen_pts,
        Stroke::new(stroke_w, border_col),
    )));
    painter.text(
        Pos2::new(rect.center().x, rect.max.y - 8.0),
        Align2::CENTER_CENTER,
        shape.slug(),
        FontId::monospace(10.0),
        to_color32(style.foreground, style.opacity),
    );
}

/// Paints a rounded media thumbnail with focus halo and centered label.
pub fn paint_thumbnail(
    painter: &egui::Painter,
    rect: Rect,
    style: &ResolvedWidgetStyle,
    label: &str,
) {
    let r = CornerRadius::same(18);
    let border = style
        .border
        .map_or(Stroke::NONE, |b| Stroke::new(1.0, to_color32(b, 1.0)));
    painter.rect(
        rect,
        r,
        to_color32(style.background, style.opacity),
        border,
        StrokeKind::Inside,
    );
    draw_focus_halo(painter, rect, r, style);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.0),
        to_color32(style.foreground, style.opacity),
    );
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, Rect, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{DecoratorButtonVariant, InteractionState, MaterialShape};
    use vstrem_ui_theme::{ResolvedTheme, resolve_button_style};

    use super::paint_shape_crop;

    #[test]
    fn paints_material_shape_crop_mesh_headlessly() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let style = resolve_button_style(
            &theme.palette,
            &d,
            DecoratorButtonVariant::PrimaryFilled,
            InteractionState::VrFocused,
        );
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(84.0, 84.0));
            paint_shape_crop(ui.painter(), rect, MaterialShape::Cookie9Sided, &style);
            paint_shape_crop(ui.painter(), rect, MaterialShape::Heart, &style);
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        Ok(())
    }
}
