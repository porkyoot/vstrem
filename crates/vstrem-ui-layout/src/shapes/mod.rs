//! Pure Material Design 3 Expressive 35-shape library and clipping decorator algebra.

mod material_shape;
mod recipe;
mod rounded_polygon;
mod shape_defs_geom;
mod shape_defs_organic;

pub use material_shape::{MaterialShape, ShapeCropDecorator};
use rounded_polygon::sample_normalized_polygon;
use shape_defs_geom::geometric_shape_points;
use shape_defs_organic::organic_shape_points;

/// Samples any of the 35 official [`MaterialShape`]s into a normalized `[0, 1] x [0, 1]` closed polyline.
#[must_use]
pub fn sample_material_shape(shape: MaterialShape) -> Vec<[f32; 2]> {
    let pts = geometric_shape_points(shape)
        .or_else(|| organic_shape_points(shape))
        .unwrap_or_default();
    sample_normalized_polygon(&pts)
}

/// Pure ray-casting point-in-polygon check for normalized shape crop hit-testing.
#[must_use]
pub fn shape_contains_point(poly: &[[f32; 2]], point: [f32; 2]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let [px, py] = point;
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let [xi, yi] = poly[i];
        let [xj, yj] = poly[j];
        let crosses_y = (yi > py) != (yj > py);
        if crosses_y {
            let x_hit = (xj - xi) * (py - yi) / (yj - yi) + xi;
            if px < x_hit {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::rounded_polygon::{
        PointNRound, repeat_points, sample_normalized_polygon, star_points, transform_points,
    };
    use super::{MaterialShape, sample_material_shape, shape_contains_point};

    #[test]
    fn every_one_of_35_material_shapes_samples_cleanly_in_unit_square() {
        for shape in MaterialShape::ALL {
            let poly = sample_material_shape(shape);
            assert!(poly.len() >= 4, "shape {} too few vertices", shape.slug());
            for &[x, y] in &poly {
                assert!(x.is_finite() && y.is_finite());
                assert!((-0.001..=1.001).contains(&x));
                assert!((-0.001..=1.001).contains(&y));
            }
            assert!(
                shape_contains_point(&poly, [0.5, 0.5]),
                "shape {} should contain center (0.5, 0.5)",
                shape.slug()
            );
            assert!(!shape_contains_point(&poly, [-0.5, -0.5]));
        }
        assert!(!shape_contains_point(&[], [0.5, 0.5]));
        let tri = [[0.0, 0.0], [1.0, 0.0], [0.8, 1.0]];
        assert!(shape_contains_point(&tri, [0.6, 0.5]));
        assert!(!shape_contains_point(&tri, [0.95, 0.5]));
        assert!(!shape_contains_point(&tri, [0.25, 0.5]));
        assert!(shape_contains_point(&tri, [0.5, 0.25]));
    }

    #[test]
    fn rounded_polygon_rotational_mirrored_star_and_transform_are_exact() {
        assert_eq!(
            repeat_points(&[PointNRound::sharp(1.0, 0.5)], 0, false).len(),
            0
        );
        let rot = repeat_points(&[PointNRound::sharp(1.0, 0.5)], 4, false);
        assert_eq!(rot.len(), 4);
        assert!((rot[1].x - 0.5).abs() < 1e-5 && (rot[1].y - 1.0).abs() < 1e-5);
        assert!((rot[2].x - 0.0).abs() < 1e-5 && (rot[2].y - 0.5).abs() < 1e-5);
        assert!((rot[3].x - 0.5).abs() < 1e-5 && (rot[3].y - 0.0).abs() < 1e-5);

        let mir = repeat_points(
            &[PointNRound::sharp(1.0, 0.5), PointNRound::sharp(0.8, 0.7)],
            2,
            true,
        );
        assert_eq!(mir.len(), 6);
        assert!((mir[2].x + mir[1].x - 1.0).abs() < 1e-4 && (mir[2].y - mir[1].y).abs() < 1e-4);

        let star = star_points(4, 0.4, 0.1, 45.0);
        assert_eq!(star.len(), 8);
        assert!((star[0].x - star[0].y).abs() < 1e-5 && star[0].x > 1.0);
        let d1 = (star[1].x - 0.5).hypot(star[1].y - 0.5);
        assert!((d1 - 0.4).abs() < 1e-5);

        let tr = transform_points(&[PointNRound::sharp(1.0, 0.75)], 2.0, 0.5, 90.0);
        assert!((tr[0].x - 0.375).abs() < 1e-5 && (tr[0].y - 1.5).abs() < 1e-5);

        let deg = [
            PointNRound::round(0.0, 0.0, 0.2),
            PointNRound::round(0.0, 0.0, 0.2),
            PointNRound::round(1.0, 0.0, 0.2),
            PointNRound::round(0.5, 1.0, 0.2),
        ];
        let deg_poly = sample_normalized_polygon(&deg);
        assert!(deg_poly.len() >= 10);

        let sq = [
            PointNRound::round(0.0, 0.0, 0.2),
            PointNRound::round(1.0, 0.0, 0.2),
            PointNRound::round(1.0, 1.0, 0.2),
            PointNRound::round(0.0, 1.0, 0.0),
        ];
        let sq_poly = sample_normalized_polygon(&sq);
        assert_eq!(sq_poly.len(), 34);
        assert!((sq_poly[0][0] - 0.0).abs() < 1e-4);
        assert!((sq_poly[0][1] - 0.2).abs() < 1e-4);
        assert!((sq_poly[5][0] - 0.05).abs() < 1e-3);
        assert!((sq_poly[5][1] - 0.05).abs() < 1e-3);
        assert!((sq_poly[10][0] - 0.2).abs() < 1e-4);
        assert!((sq_poly[10][1] - 0.0).abs() < 1e-4);
        assert!((sq_poly[33][0] - 0.0).abs() < 1e-4);
        assert!((sq_poly[33][1] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn rounded_polygon_handles_non_unit_edges_and_degeneracy() {
        assert_eq!(repeat_points(&[], 4, false), Vec::new());
        let rect = [
            PointNRound::round(0.0, 0.0, 0.2),
            PointNRound::round(2.0, 0.0, 0.2),
            PointNRound::round(2.0, 4.0, 0.2),
            PointNRound::round(0.0, 4.0, 0.2),
        ];
        let rect_poly = sample_normalized_polygon(&rect);
        assert_eq!(rect_poly.len(), 44);
        assert!(
            rect_poly
                .iter()
                .all(|p| p[0].is_finite() && p[1].is_finite())
        );
        assert!((rect_poly[0][1] - 0.05).abs() < 1e-3);
        assert!((rect_poly[10][0] - rect_poly[0][0] - 0.05).abs() < 1e-3);

        let tiny = [
            PointNRound::round(0.0, 0.0, 0.5),
            PointNRound::round(0.2, 0.0, 0.5),
            PointNRound::round(0.2, 0.2, 0.5),
            PointNRound::round(0.0, 0.2, 0.5),
        ];
        let tiny_poly = sample_normalized_polygon(&tiny);
        assert!((tiny_poly[0][1] - 0.48).abs() < 1e-3);

        let near_deg = [
            PointNRound::round(0.0, 0.0, 0.2),
            PointNRound::round(1e-6, 0.0, 0.2),
            PointNRound::round(1.0, 0.0, 0.2),
            PointNRound::round(0.5, 1.0, 0.2),
        ];
        let near_deg_poly = sample_normalized_polygon(&near_deg);
        assert_eq!(near_deg_poly.len(), 24);
        assert!(
            near_deg_poly
                .iter()
                .all(|p| p[0].is_finite() && p[1].is_finite())
        );

        let boundary = [
            PointNRound::round(0.0, 0.0, 0.2),
            PointNRound::round(1e-5, 0.0, 0.2),
            PointNRound::round(1.0, 0.0, 0.2),
            PointNRound::round(0.5, 1.0, 0.2),
        ];
        assert_eq!(sample_normalized_polygon(&boundary).len(), 44);
    }
}
