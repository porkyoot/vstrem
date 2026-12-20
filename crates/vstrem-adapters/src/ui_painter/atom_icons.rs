//! Material Design 3 Expressive vector icons, focus halos, icon buttons, switches, and comparators.

use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_layout::{IconGlyph, MaterialSymbolSpec};
use vstrem_ui_theme::ResolvedWidgetStyle;

pub use super::box_painter::to_color32;

fn draw_play_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(center.x - 4.0, center.y - 6.0),
        Pos2::new(center.x + 6.0, center.y),
        Pos2::new(center.x - 4.0, center.y + 6.0),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

fn draw_segments(painter: &egui::Painter, center: Pos2, segs: &[[f32; 4]], stroke: Stroke) {
    for &[x0, y0, x1, y1] in segs {
        painter.line_segment(
            [
                Pos2::new(center.x + x0, center.y + y0),
                Pos2::new(center.x + x1, center.y + y1),
            ],
            stroke,
        );
    }
}

const CHECK_SEGS: &[[f32; 4]] = &[[-5.5, 0.0, -1.2, 4.5], [-1.2, 4.5, 6.0, -4.5]];
const CROSS_SEGS: &[[f32; 4]] = &[[-5.0, -5.0, 5.0, 5.0], [5.0, -5.0, -5.0, 5.0]];

fn draw_sparkle_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(center.x, center.y - 7.0),
        Pos2::new(center.x + 6.0, center.y),
        Pos2::new(center.x, center.y + 7.0),
        Pos2::new(center.x - 6.0, center.y),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Draws a crisp optical vector glyph centered at `center` (Material Symbol CDN with vector fallback).
pub fn draw_vector_icon(painter: &egui::Painter, center: Pos2, icon: IconGlyph, color: Color32) {
    let spec = MaterialSymbolSpec::from_glyph(icon, true);
    let box_rect = Rect::from_center_size(center, Vec2::splat(20.0));
    if super::material_icons::try_paint_material_symbol(painter, box_rect, &spec, color) {
        return;
    }
    let stroke = Stroke::new(2.0, color);
    match icon {
        IconGlyph::Play => draw_play_icon(painter, center, color),
        IconGlyph::Check | IconGlyph::Commit => draw_segments(painter, center, CHECK_SEGS, stroke),
        IconGlyph::Discard => draw_segments(painter, center, CROSS_SEGS, stroke),
        IconGlyph::Particles | IconGlyph::Light => draw_sparkle_icon(painter, center, color),
        _ => {
            painter.circle_stroke(center, 6.0, stroke);
            painter.circle_filled(center, 2.2, color);
        }
    }
}

/// Draws an optional Solarized Cyan VR focus halo around `rect` (`2px` ring at `3px` external gap).
pub fn draw_focus_halo(
    painter: &egui::Painter,
    rect: Rect,
    rounding: CornerRadius,
    style: &ResolvedWidgetStyle,
) {
    if let Some(halo) = style.focus_halo {
        let halo_r = CornerRadius::same(rounding.nw.saturating_add(3));
        painter.rect_stroke(
            rect.expand(halo.width_px + 1.0),
            halo_r,
            Stroke::new(halo.width_px, to_color32(halo.color, 1.0)),
            StrokeKind::Outside,
        );
    }
}

/// Converts a resolved widget radius into a clamped `egui::CornerRadius` for `rect`.
pub fn corner_radius_for(rect: Rect, style: &ResolvedWidgetStyle) -> CornerRadius {
    let max_r = (rect.height() * 0.5).min(255.0);
    let r = style.corner_radius_px.min(max_r);
    let b = vstrem_tokens::f32_to_u8_round(r.max(0.0));
    CornerRadius::same(b)
}

/// Paints an M3 Expressive [`vstrem_ui_layout::IconButton`].
pub fn paint_icon_button(
    painter: &egui::Painter,
    rect: Rect,
    icon: IconGlyph,
    style: &ResolvedWidgetStyle,
) {
    let rounding = corner_radius_for(rect, style);
    let stroke = style.border.map_or(Stroke::NONE, |b| {
        Stroke::new(1.5, to_color32(b, style.opacity))
    });
    painter.rect(
        rect,
        rounding,
        to_color32(style.background, style.opacity),
        stroke,
        StrokeKind::Inside,
    );
    draw_focus_halo(painter, rect, rounding, style);
    draw_vector_icon(
        painter,
        rect.center(),
        icon,
        to_color32(style.foreground, style.opacity),
    );
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, Rect, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{DecoratorButtonVariant, IconGlyph, InteractionState};
    use vstrem_ui_theme::{ResolvedTheme, resolve_button_style};

    use super::paint_icon_button;

    #[test]
    fn paints_icon_button_headlessly() -> Result<(), vstrem_tokens::TokenError> {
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
            let r = Rect::from_min_size(Pos2::ZERO, Vec2::new(56.0, 56.0));
            for glyph in [IconGlyph::Play, IconGlyph::Camera, IconGlyph::Check] {
                paint_icon_button(ui.painter(), r, glyph, &style);
            }
        });
        assert!(out.shapes.len() >= 3);
        let first_radius = super::corner_radius_for(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(56.0, 40.0)),
            &style,
        );
        assert!(first_radius.nw <= 20);
        out.textures_delta.clear();
        Ok(())
    }
}
