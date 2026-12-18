//! Targeted algebraic and geometric tests killing surviving geometry/SVG mutants in `vstrem-ui-layout`.

use vstrem_ui_layout::icons::{extract_svg_paths, parse_svg_path_contours, parse_svg_viewbox};
use vstrem_ui_layout::shapes::{MaterialShape, sample_material_shape, shape_contains_point};

#[test]
fn shape_contains_point_non_unit_slope_and_exact_edge() {
    let tri = [[0.0, 0.0], [2.0, 0.4], [0.8, 2.0]];
    assert!(shape_contains_point(&tri, [0.8, 0.8]));
    assert!(!shape_contains_point(&tri, [1.5, 1.2]));
    assert!(!shape_contains_point(&tri, [0.2, 1.2]));

    let sq = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    assert!(!shape_contains_point(&sq, [1.0, 0.5]));
}

#[test]
fn organic_shapes_preserve_top_orientation_and_puffy_lobes() {
    for shape in [MaterialShape::Cookie9Sided, MaterialShape::Cookie12Sided] {
        let poly = sample_material_shape(shape);
        assert!(
            poly[0][1] < 0.2,
            "{} peak 0 should be at top (y < 0.2), got {}",
            shape.slug(),
            poly[0][1]
        );
    }

    let puffy = sample_material_shape(MaterialShape::Puffy);
    assert!(shape_contains_point(&puffy, [0.56, 0.12]));
    assert!(!shape_contains_point(&puffy, [0.50, 0.02]));
}

#[test]
fn svg_quad_bezier_and_extract_paths_are_exact() {
    let vb = parse_svg_viewbox(r#"<svg viewBox="0 0 100 100">"#);
    let contours = parse_svg_path_contours("M10 20 Q30 50 70 90 Z", vb);
    assert_eq!(contours.len(), 1);
    assert_eq!(contours[0].len(), 9);
    assert!((contours[0][4][0] - 0.35).abs() < 1e-5);
    assert!((contours[0][4][1] - 0.525).abs() < 1e-5);
    assert!((contours[0][8][0] - 0.7).abs() < 1e-5);
    assert!((contours[0][8][1] - 0.9).abs() < 1e-5);

    let paths = extract_svg_paths(r#"<path d=""/><path d="M1 1"/>"#);
    assert_eq!(paths, vec!["", "M1 1"]);
}
