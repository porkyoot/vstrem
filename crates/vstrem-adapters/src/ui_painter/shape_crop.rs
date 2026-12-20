//! Material Design 3 Expressive 35-shape polygon crop & tonal mesh renderer.

use egui::epaint::PathShape;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_tokens::ThemePalette;
use vstrem_ui_layout::{MaterialShape, sample_material_shape};
use vstrem_ui_theme::{ResolvedWidgetStyle, ThemeColor};

use super::atom_icons::draw_focus_halo;
use super::box_painter::to_color32;
use super::m3_shapes::build_concave_shape_mesh;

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
    let mesh = build_concave_shape_mesh(&screen_pts, fill);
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

fn paint_alpha_checker(painter: &egui::Painter, rect: Rect, palette: &ThemePalette) {
    let a = to_color32(ThemeColor::from_lab(palette.surface_alpha_checker_a), 1.0);
    let b = to_color32(ThemeColor::from_lab(palette.surface_alpha_checker_b), 1.0);
    let tile = 10.0_f32;
    let clipped = painter.with_clip_rect(rect);
    let cols = vstrem_tokens::f32_to_u8_round((rect.width() / tile).ceil());
    let rows = vstrem_tokens::f32_to_u8_round((rect.height() / tile).ceil());
    for r in 0..rows {
        for c in 0..cols {
            let color = if (r + c) % 2 == 0 { a } else { b };
            let cell = Rect::from_min_size(
                Pos2::new(
                    f32::from(c).mul_add(tile, rect.min.x),
                    f32::from(r).mul_add(tile, rect.min.y),
                ),
                Vec2::splat(tile),
            );
            clipped.rect_filled(cell, CornerRadius::ZERO, color);
        }
    }
}

/// Parameters for painting a [`vstrem_ui_layout::RoundedMediaThumbnail`].
pub struct ThumbnailDraw<'a> {
    pub style: &'a ResolvedWidgetStyle,
    pub palette: &'a ThemePalette,
    pub label: &'a str,
}

fn paint_thumbnail_bar(painter: &egui::Painter, rect: Rect, thumb: &ThumbnailDraw<'_>) {
    let palette = thumb.palette;
    let bar = Rect::from_min_max(
        Pos2::new(rect.min.x + 2.0, rect.max.y - 30.0),
        Pos2::new(rect.max.x - 2.0, rect.max.y - 2.0),
    );
    painter.rect_filled(
        bar,
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: 16,
            se: 16,
        },
        to_color32(
            ThemeColor::from_lab(palette.surface_container_highest),
            0.92,
        ),
    );
    let pill = Rect::from_min_max(
        Pos2::new(bar.max.x - 46.0, bar.center().y - 9.0),
        Pos2::new(bar.max.x - 4.0, bar.center().y + 9.0),
    );
    painter.rect_filled(
        pill,
        CornerRadius::same(9),
        to_color32(ThemeColor::from_lab(palette.primary_container), 1.0),
    );
    painter.text(
        pill.center(),
        Align2::CENTER_CENTER,
        "VRM 1.0",
        FontId::monospace(8.5),
        to_color32(ThemeColor::from_lab(palette.on_primary_container), 1.0),
    );
    let title_rect = Rect::from_min_max(
        Pos2::new(bar.min.x + 6.0, bar.min.y),
        Pos2::new(pill.min.x - 4.0, bar.max.y),
    );
    painter.with_clip_rect(title_rect).text(
        Pos2::new(title_rect.min.x, bar.center().y),
        Align2::LEFT_CENTER,
        thumb.label,
        FontId::proportional(10.5),
        to_color32(
            ThemeColor::from_lab(palette.on_surface),
            thumb.style.opacity,
        ),
    );
}

/// Paints a `18px` rounded media thumbnail with alpha checkerboard, centered silhouette, and bottom metadata pill.
pub fn paint_thumbnail(painter: &egui::Painter, rect: Rect, thumb: &ThumbnailDraw<'_>) {
    let style = thumb.style;
    let palette = thumb.palette;
    let r = CornerRadius::same(18);
    paint_alpha_checker(painter, rect.shrink(2.0), palette);
    let sil_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.center().y - 10.0),
        Vec2::splat((rect.height() * 0.44).max(28.0)),
    );
    let poly = sample_material_shape(MaterialShape::Flower);
    let sil_pts = map_to_rect(&poly, sil_rect);
    let sil_col = to_color32(ThemeColor::from_lab(palette.primary_container), 0.9);
    painter.add(egui::Shape::mesh(build_concave_shape_mesh(
        &sil_pts, sil_col,
    )));
    paint_thumbnail_bar(painter, rect, thumb);
    let border = style
        .border
        .map_or(Stroke::NONE, |b| Stroke::new(1.5, to_color32(b, 1.0)));
    painter.rect_stroke(rect, r, border, StrokeKind::Inside);
    draw_focus_halo(painter, rect, r, style);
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
