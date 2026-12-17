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
    }
}
