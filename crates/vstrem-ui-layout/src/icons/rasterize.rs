//! Pure 4×4 supersampled non-zero winding scanline rasterizer for Material Symbols SVGs.

use super::svg_cursor::parse_svg_viewbox;
use super::svg_path::{extract_svg_paths, parse_svg_path_contours};

fn edge_winding(prev: [f32; 2], curr: [f32; 2], pt: [f32; 2]) -> i32 {
    let cross =
        (curr[0] - prev[0]).mul_add(pt[1] - prev[1], -(pt[0] - prev[0]) * (curr[1] - prev[1]));
    if prev[1] <= pt[1] && curr[1] > pt[1] && cross > 0.0 {
        1
    } else if prev[1] > pt[1] && curr[1] <= pt[1] && cross < 0.0 {
        -1
    } else {
        0
    }
}

fn winding_number(contours: &[Vec<[f32; 2]>], pt: [f32; 2]) -> i32 {
    let mut winding = 0_i32;
    for poly in contours {
        let Some(&last) = poly.last() else {
            continue;
        };
        if poly.len() < 3 {
            continue;
        }
        let mut prev = last;
        for &curr in poly {
            winding += edge_winding(prev, curr, pt);
            prev = curr;
        }
    }
    winding
}

fn sample_pixel_alpha(contours: &[Vec<[f32; 2]>], x: usize, y: usize, inv: f32) -> u8 {
    let fx = f32::from(u16::try_from(x).unwrap_or(0));
    let fy = f32::from(u16::try_from(y).unwrap_or(0));
    let mut hits = 0_u8;
    for sy in 0..4_u8 {
        let py = (f32::from(sy) + 0.5).mul_add(0.25, fy) * inv;
        for sx in 0..4_u8 {
            let px = (f32::from(sx) + 0.5).mul_add(0.25, fx) * inv;
            if winding_number(contours, [px, py]) != 0 {
                hits += 1;
            }
        }
    }
    hits.saturating_mul(17)
}

/// Rasterizes normalized `[0, 1]^2` `contours` into a `size_px * size_px` anti-aliased alpha mask (`0..=255`).
#[must_use]
pub fn rasterize_contours_alpha(contours: &[Vec<[f32; 2]>], size_px: usize) -> Vec<u8> {
    if size_px == 0 || contours.is_empty() {
        return vec![0; size_px * size_px];
    }
    let inv = 1.0 / f32::from(u16::try_from(size_px).unwrap_or(1));
    let mut alpha = vec![0_u8; size_px * size_px];
    for y in 0..size_px {
        for x in 0..size_px {
            alpha[y * size_px + x] = sample_pixel_alpha(contours, x, y, inv);
        }
    }
    alpha
}

/// Parses and rasterizes a Material Symbols SVG string into a `size_px * size_px` alpha mask.
#[must_use]
pub fn rasterize_svg_alpha(svg: &str, size_px: usize) -> Vec<u8> {
    let vb = parse_svg_viewbox(svg);
    let mut contours = Vec::new();
    for path_d in extract_svg_paths(svg) {
        contours.extend(parse_svg_path_contours(path_d, vb));
    }
    rasterize_contours_alpha(&contours, size_px)
}

#[cfg(test)]
mod tests {
    use super::{rasterize_contours_alpha, rasterize_svg_alpha};

    #[test]
    fn rasterizes_material_symbol_with_nonzero_winding_hole() {
        let svg = r#"<svg viewBox="0 -960 960 960"><path d="M240-200h120v-240h240v240h120v-360L480-740 240-560v360Zm-80 80v-480l320-240 320 240v480H520v-240h-80v240H160Z"/></svg>"#;
        let mask = rasterize_svg_alpha(svg, 32);
        assert_eq!(mask.len(), 32 * 32);
        let filled_pixels = mask.iter().filter(|&&a| a > 128).count();
        assert!(filled_pixels > 80 && filled_pixels < 900);
        assert_eq!(mask[0], 0);
        assert_eq!(rasterize_svg_alpha("", 16).iter().sum::<u8>(), 0);
    }

    #[test]
    fn rasterizes_hole_antialiasing_and_ignores_degenerate_contours() {
        let outer = vec![[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]];
        let hole = vec![[0.3, 0.3], [0.3, 0.7], [0.7, 0.7], [0.7, 0.3]];
        let deg = vec![[0.0, 0.0], [1.0, 1.0]];
        let mask = rasterize_contours_alpha(&[outer, hole, deg], 20);
        assert_eq!(mask[10 * 20 + 10], 0);
        assert_eq!(
            super::winding_number(
                &[vec![[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]]],
                [0.5, 0.5]
            ),
            1
        );
        assert_eq!(
            super::winding_number(
                &[vec![[0.1, 0.1], [0.1, 0.9], [0.9, 0.9], [0.9, 0.1]]],
                [0.5, 0.5]
            ),
            -1
        );
        assert_eq!(super::edge_winding([0.0, 0.5], [0.0, 1.0], [-0.5, 0.5]), 1);
        assert_eq!(super::edge_winding([0.0, 0.5], [0.0, 0.0], [-0.5, 0.5]), 0);
        assert_eq!(super::edge_winding([0.0, 1.0], [0.0, 0.5], [-0.5, 0.5]), -1);
        assert_eq!(super::edge_winding([0.0, 0.0], [0.0, 0.5], [-0.5, 0.5]), 0);
        assert_eq!(super::edge_winding([0.0, 0.0], [0.0, 1.0], [0.0, 0.5]), 0);
        assert_eq!(super::edge_winding([0.0, 1.0], [0.0, 0.0], [0.0, 0.5]), 0);
        assert_eq!(
            rasterize_contours_alpha(&[vec![[0.1, 0.1], [0.6, 0.1], [0.6, 0.6], [0.1, 0.6]]], 1),
            vec![68]
        );
        assert_eq!(
            rasterize_contours_alpha(&[vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]], 0),
            Vec::<u8>::new()
        );
        assert_eq!(mask[4 * 20 + 10], 255);

        let tri = vec![[0.05, 0.05], [0.95, 0.05], [0.05, 0.95]];
        let aa = rasterize_contours_alpha(&[tri], 16);
        assert!(aa.iter().any(|&a| a > 0 && a < 255));
        assert!(aa.contains(&255));
    }
}
