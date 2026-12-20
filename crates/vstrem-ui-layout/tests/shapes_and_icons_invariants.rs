//! High-precision algebraic & geometric invariant tests for `shapes` and `icons`.

use std::collections::BTreeSet;

use vstrem_ui_layout::icons::{
    MaterialSymbolGrade, MaterialSymbolOpticalSize, MaterialSymbolSpec, MaterialSymbolStyle,
    MaterialSymbolWeight, SvgViewBox, extract_svg_paths, glyph_to_material_name,
    material_name_to_glyph, parse_svg_path_contours, parse_svg_viewbox, rasterize_contours_alpha,
    rasterize_svg_alpha,
};
use vstrem_ui_layout::{IconGlyph, MaterialShape, sample_material_shape, shape_contains_point};

#[test]
fn shape_contains_point_handles_triangles_boundaries_and_concave_rays() {
    let tri = [[0.0_f32, 0.0], [1.0, 0.0], [0.5, 1.0]];
    assert!(shape_contains_point(&tri, [0.5, 0.3]));
    assert!(!shape_contains_point(&tri, [0.1, 0.9]));
    assert!(!shape_contains_point(&tri, [0.9, 0.9]));
    assert!(!shape_contains_point(&tri, [1.5, 0.3]));
    assert!(!shape_contains_point(&[[0.0, 0.0], [1.0, 1.0]], [0.5, 0.5]));
}

#[test]
fn material_shapes_preserve_distinct_silhouettes_and_aspect_ratios() {
    let square = sample_material_shape(MaterialShape::Square);
    let semi = sample_material_shape(MaterialShape::SemiCircle);
    let oval = sample_material_shape(MaterialShape::Oval);
    let puffy = sample_material_shape(MaterialShape::Puffy);
    let arrow = sample_material_shape(MaterialShape::Arrow);
    let heart = sample_material_shape(MaterialShape::Heart);
    assert_ne!(square, semi);
    assert_ne!(oval, square);
    let semi_min_y = semi.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let semi_max_y = semi.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
    assert!(semi_max_y - semi_min_y < 0.75);
    let puffy_min_y = puffy.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let puffy_max_y = puffy.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
    assert!(puffy_max_y - puffy_min_y < 0.85);
    assert!(!shape_contains_point(&arrow, [0.1, 0.1]));
    assert!(!shape_contains_point(&heart, [0.1, 0.95]));
}

#[test]
fn material_symbol_axes_cache_paths_and_glyph_bijectivity_hold() {
    let weights = [
        (MaterialSymbolWeight::W100, "wght100"),
        (MaterialSymbolWeight::W200, "wght200"),
        (MaterialSymbolWeight::W300, "wght300"),
        (MaterialSymbolWeight::W400, "default"),
        (MaterialSymbolWeight::W500, "wght500"),
        (MaterialSymbolWeight::W600, "wght600"),
        (MaterialSymbolWeight::W700, "wght700"),
    ];
    for (w, expected) in weights {
        assert_eq!(
            MaterialSymbolSpec::new("home")
                .with_weight(w)
                .axes_segment(),
            expected
        );
    }
    for (st, slug) in [
        (MaterialSymbolStyle::Outlined, "outlined"),
        (MaterialSymbolStyle::Rounded, "rounded"),
        (MaterialSymbolStyle::Sharp, "sharp"),
    ] {
        let rel = MaterialSymbolSpec::new("star")
            .with_style(st)
            .with_grade(MaterialSymbolGrade::Low)
            .with_optical_size(MaterialSymbolOpticalSize::Px48)
            .cache_rel_path();
        assert_eq!(
            rel.as_deref(),
            Some(format!("{slug}/star/gradN25_48px.svg").as_str())
        );
    }

    let mut seen_names = BTreeSet::new();
    for glyph in IconGlyph::ALL {
        let name = glyph_to_material_name(glyph);
        assert!(
            seen_names.insert(name),
            "duplicate Material Symbol name `{name}` for {glyph:?}"
        );
        assert_eq!(material_name_to_glyph(name), Some(glyph));
    }
    assert_eq!(seen_names.len(), IconGlyph::ALL.len());
}

#[test]
fn svg_path_parser_handles_arcs_scientific_notation_quotes_and_separated_ctrl_reflection() {
    let custom_svg = "<svg viewBox='0 0 100 100'><path d='M1e1 1e1 L90 10 Q95 50 90 90 T10 90 C5 70 5 30 10 10 Z'/><path d=\"m30 50 a20 20 0 1 0 40 0 a20 20 0 1 0 -40 0 z\"/></svg>";
    let vb = parse_svg_viewbox(custom_svg);
    assert_eq!(
        vb,
        SvgViewBox {
            min_x: 0.0,
            min_y: 0.0,
            width: 100.0,
            height: 100.0,
        }
    );
    let paths = extract_svg_paths(custom_svg);
    assert_eq!(paths.len(), 2);
    let c0 = parse_svg_path_contours(paths[0], vb);
    let c1 = parse_svg_path_contours(paths[1], vb);
    assert_eq!(c0.len(), 1);
    assert_eq!(c1.len(), 1);
    let alpha = rasterize_svg_alpha(custom_svg, 24);
    assert_eq!(alpha.len(), 24 * 24);
    assert_eq!(alpha[0], 0);
    assert!(alpha[12 * 24 + 4] > 180);
    // Center of the counter-clockwise circular arc hole (50, 50) -> pixel (12, 12) must be hollow!
    assert_eq!(alpha[12 * 24 + 12], 0);

    let circle_svg = "<svg viewBox='0 0 100 100'><path d='M10 50 A40 40 0 1 1 90 50 A40 40 0 1 1 10 50 Z'/></svg>";
    let circle_alpha = rasterize_svg_alpha(circle_svg, 24);
    assert_eq!(circle_alpha[0], 0);
    assert_eq!(circle_alpha[12 * 24 + 12], 255);
    assert!(rasterize_contours_alpha(&[], 8).iter().all(|&a| a == 0));
    assert_eq!(rasterize_contours_alpha(&c0, 0).len(), 0);

    // W3C SVG 1.1: `S` after `Q` must NOT reflect the quadratic control point (c1 == cur),
    // and `T` after `C` must NOT reflect the cubic control point (ctrl == cur).
    let unit_vb = SvgViewBox {
        min_x: 0.0,
        min_y: 0.0,
        width: 100.0,
        height: 100.0,
    };
    let q_then_s = parse_svg_path_contours("M0 0 Q0 100 50 50 S100 50 100 0 L100 100 Z", unit_vb);
    let q_then_c =
        parse_svg_path_contours("M0 0 Q0 100 50 50 C50 50 100 50 100 0 L100 100 Z", unit_vb);
    assert_eq!(q_then_s, q_then_c);

    let c_then_t = parse_svg_path_contours("M0 0 C0 100 20 100 50 50 T100 0 L100 100 Z", unit_vb);
    let c_then_q =
        parse_svg_path_contours("M0 0 C0 100 20 100 50 50 Q50 50 100 0 L100 100 Z", unit_vb);
    assert_eq!(c_then_t, c_then_q);
}
