//! Analytically rounded checkerboard and capsule clip polygon helpers for `ui_painter`.

use egui::{Color32, CornerRadius, Mesh, Pos2, Rect};
use vstrem_tokens::ThemePalette;
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::m3_shapes::build_concave_shape_mesh;

#[derive(Clone, Copy)]
struct CornerArc {
    center: Pos2,
    start: f32,
    end: f32,
}

fn rounded_rect_mesh(rect: Rect, radius: f32, fill: Color32) -> Mesh {
    let r = radius
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5)
        .max(0.0);
    let mut pts = Vec::with_capacity(36);
    let corners = [
        CornerArc {
            center: Pos2::new(rect.max.x - r, rect.min.y + r),
            start: -std::f32::consts::FRAC_PI_2,
            end: 0.0_f32,
        },
        CornerArc {
            center: Pos2::new(rect.max.x - r, rect.max.y - r),
            start: 0.0_f32,
            end: std::f32::consts::FRAC_PI_2,
        },
        CornerArc {
            center: Pos2::new(rect.min.x + r, rect.max.y - r),
            start: std::f32::consts::FRAC_PI_2,
            end: std::f32::consts::PI,
        },
        CornerArc {
            center: Pos2::new(rect.min.x + r, rect.min.y + r),
            start: std::f32::consts::PI,
            end: 3.0 * std::f32::consts::FRAC_PI_2,
        },
    ];
    for arc in corners {
        for step in 0..=8_u8 {
            let t = f32::from(step) / 8.0;
            let a = (arc.end - arc.start).mul_add(t, arc.start);
            pts.push(Pos2::new(
                r.mul_add(a.cos(), arc.center.x),
                r.mul_add(a.sin(), arc.center.y),
            ));
        }
    }
    build_concave_shape_mesh(&pts, fill)
}

/// Computes the vertical half-height inside a capsule of radius `r` at horizontal offset `dx`.
#[must_use]
pub(super) fn capsule_half_height(dx: f32, width: f32, radius: f32) -> f32 {
    let r = radius.min(width * 0.5).max(0.0);
    if dx < r {
        let d = r - dx.max(0.0);
        r.mul_add(r, -(d * d)).max(0.0).sqrt()
    } else if width - dx < r {
        let d = r - (width - dx).max(0.0);
        r.mul_add(r, -(d * d)).max(0.0).sqrt()
    } else {
        r
    }
}

/// Geometry parameters for painting a rounded alpha checkerboard.
#[derive(Clone, Copy)]
pub(super) struct CheckerMask {
    pub radius: f32,
    pub tile: f32,
}

#[derive(Clone, Copy)]
struct TileClip {
    outer: Rect,
    radius: f32,
    color: Color32,
}

/// Paints a rounded alpha checkerboard strictly masked inside `mask.radius` (zero AABB bleed).
pub(super) fn paint_alpha_checker_rounded(
    painter: &egui::Painter,
    rect: Rect,
    mask: CheckerMask,
    palette: &ThemePalette,
) {
    let a = to_color32(ThemeColor::from_lab(palette.surface_alpha_checker_a), 1.0);
    let b = to_color32(ThemeColor::from_lab(palette.surface_alpha_checker_b), 1.0);
    let r = mask
        .radius
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5)
        .max(0.0);
    painter.add(egui::Shape::mesh(rounded_rect_mesh(rect, r, a)));
    let tile = mask.tile;
    let cols = vstrem_tokens::f32_to_usize_round_clamped((rect.width() / tile).ceil(), 128).max(1);
    let rows = vstrem_tokens::f32_to_usize_round_clamped((rect.height() / tile).ceil(), 96).max(1);
    let clip = TileClip {
        outer: rect,
        radius: r,
        color: b,
    };
    for row in 0..rows {
        for col in 0..cols {
            if (row + col) % 2 == 0 {
                continue;
            }
            let x0 = f32::from(u16::try_from(col).unwrap_or(0)).mul_add(tile, rect.min.x);
            let y0 = f32::from(u16::try_from(row).unwrap_or(0)).mul_add(tile, rect.min.y);
            let cell = Rect::from_min_max(
                Pos2::new(x0, y0),
                Pos2::new((x0 + tile).min(rect.max.x), (y0 + tile).min(rect.max.y)),
            );
            paint_checker_tile_clipped(painter, cell, clip);
        }
    }
}

fn paint_checker_tile_clipped(painter: &egui::Painter, cell: Rect, clip: TileClip) {
    let outer = clip.outer;
    let r = clip.radius;
    let c = cell.center();
    let dx = ((c.x - outer.center().x).abs() - outer.width().mul_add(0.5, -r)).max(0.0);
    let dy = ((c.y - outer.center().y).abs() - outer.height().mul_add(0.5, -r)).max(0.0);
    if dx.hypot(dy) > r {
        return;
    }
    let rad = CornerRadius {
        nw: corner_clamp(cell.min.x - outer.min.x, cell.min.y - outer.min.y, r),
        ne: corner_clamp(outer.max.x - cell.max.x, cell.min.y - outer.min.y, r),
        sw: corner_clamp(cell.min.x - outer.min.x, outer.max.y - cell.max.y, r),
        se: corner_clamp(outer.max.x - cell.max.x, outer.max.y - cell.max.y, r),
    };
    painter.rect_filled(cell, rad, clip.color);
}

fn corner_clamp(dx: f32, dy: f32, r: f32) -> u8 {
    if dx < r && dy < r {
        let cr = (r - dx.max(0.0).min(dy.max(0.0))).clamp(0.0, r);
        vstrem_tokens::f32_to_u8_round(cr)
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::capsule_half_height;

    #[test]
    fn capsule_half_height_clips_left_and_right_caps() {
        assert!(capsule_half_height(0.0, 200.0, 14.0).abs() < 1e-4);
        assert!((capsule_half_height(14.0, 200.0, 14.0) - 14.0).abs() < 1e-4);
        assert!((capsule_half_height(100.0, 200.0, 14.0) - 14.0).abs() < 1e-4);
        assert!(capsule_half_height(200.0, 200.0, 14.0).abs() < 1e-4);
        let mid_cap = capsule_half_height(7.0, 200.0, 14.0);
        assert!(mid_cap > 12.0 && mid_cap < 13.0);
    }
}
