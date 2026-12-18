//! High-precision algebraic & geometric invariant tests for `shapes` and `icons`.

use vstrem_ui_layout::icons::{
    MaterialSymbolGrade, MaterialSymbolOpticalSize, MaterialSymbolSpec, MaterialSymbolStyle,
    MaterialSymbolWeight, SvgViewBox, extract_svg_paths, glyph_to_material_name,
    parse_svg_path_contours, parse_svg_viewbox, rasterize_contours_alpha, rasterize_svg_alpha,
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
    // SemiCircle is wider than tall (aspect 1.6:1), so its Y span is < 0.8.
    let semi_min_y = semi.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let semi_max_y = semi.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
    assert!(semi_max_y - semi_min_y < 0.75);
    // Puffy is scaled by 0.742 vertically -> Y span < 0.85.
    let puffy_min_y = puffy.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let puffy_max_y = puffy.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
    assert!(puffy_max_y - puffy_min_y < 0.85);
    // Arrow points upward (narrow top, wide base) and Heart is taller near center-bottom.
    assert!(!shape_contains_point(&arrow, [0.1, 0.1]));
    assert!(!shape_contains_point(&heart, [0.1, 0.95]));
}

#[test]
fn material_symbol_axes_and_urls_cover_all_variants() {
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
        let spec = MaterialSymbolSpec::new("home").with_weight(w);
        assert_eq!(spec.axes_segment(), expected);
    }
    let styles = [
        (MaterialSymbolStyle::Outlined, "outlined"),
        (MaterialSymbolStyle::Rounded, "rounded"),
        (MaterialSymbolStyle::Sharp, "sharp"),
    ];
    for (st, slug) in styles {
        let url = MaterialSymbolSpec::new("star")
            .with_style(st)
            .with_grade(MaterialSymbolGrade::Low)
            .with_optical_size(MaterialSymbolOpticalSize::Px48)
            .cdn_url();
        let expected = format!(
            "https://fonts.gstatic.com/s/i/short-term/release/materialsymbols{slug}/star/gradN25/48px.svg"
        );
        assert_eq!(url.as_deref(), Some(expected.as_str()));
    }
    assert_eq!(glyph_to_material_name(IconGlyph::System), "terminal");
}

#[test]
fn svg_path_parser_and_rasterizer_handle_all_commands_and_winding() {
    let custom_svg = r#"<svg viewBox="0 0 100 100"><path d="M10 10 L90 10 Q95 50 90 90 T10 90 C5 70 5 30 10 10 Z"/><path d="m30 30 h40 v40 h-40 z"/></svg>"#;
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
    assert_eq!(paths[1], "m30 30 h40 v40 h-40 z");
    let c0 = parse_svg_path_contours(paths[0], vb);
    let c1 = parse_svg_path_contours(paths[1], vb);
    assert_eq!(c0.len(), 1);
    assert_eq!(c1.len(), 1);
    let alpha = rasterize_svg_alpha(custom_svg, 24);
    assert_eq!(alpha.len(), 24 * 24);
    assert_eq!(alpha[0], 0);
    assert!(alpha[12 * 24 + 4] > 180);
    assert!(rasterize_contours_alpha(&[], 8).iter().all(|&a| a == 0));
    assert_eq!(rasterize_contours_alpha(&c0, 0).len(), 0);

    let offset_vb = SvgViewBox {
        min_x: 100.0,
        min_y: 200.0,
        width: 100.0,
        height: 100.0,
    };
    let rel_and_smooth = parse_svg_path_contours(
        "M100 200 l20 40 C120 260 140 280 150 280 S180 260 190 240",
        offset_vb,
    );
    assert_eq!(rel_and_smooth.len(), 1);
    let pts = &rel_and_smooth[0];
    assert!((pts[0][0] - 0.0).abs() < 1e-4 && (pts[0][1] - 0.0).abs() < 1e-4);
    assert!((pts[1][0] - 0.2).abs() < 1e-4 && (pts[1][1] - 0.4).abs() < 1e-4);
    assert!((pts[9][0] - 0.5).abs() < 1e-4 && (pts[9][1] - 0.8).abs() < 1e-4);
    assert!((pts[13][0] - 0.7).abs() < 1e-2 && (pts[13][1] - 0.675).abs() < 1e-2);
}
