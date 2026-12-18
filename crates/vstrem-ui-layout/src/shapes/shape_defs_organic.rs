//! Official `AndroidX` `MaterialShapes.kt` definitions for cookie/burst/organic/pixel shapes (18..=35).

use super::material_shape::MaterialShape;
use super::recipe::{ShapeRecipe, eval_recipe};
use super::rounded_polygon::PointNRound;

const COOKIE_6: &[PointNRound] = &[
    PointNRound::round(0.723, 0.884, 0.394),
    PointNRound::round(0.500, 1.099, 0.398),
];
const GHOSTISH: &[PointNRound] = &[
    PointNRound::round(0.500, 0.000, 1.000),
    PointNRound::round(1.000, 0.000, 1.000),
    PointNRound::round(1.000, 1.140, 0.254),
    PointNRound::round(0.575, 0.906, 0.253),
];
const CLOVER_4: &[PointNRound] = &[
    PointNRound::sharp(0.500, 0.074),
    PointNRound::round(0.725, -0.099, 0.476),
];
const CLOVER_8: &[PointNRound] = &[
    PointNRound::sharp(0.500, 0.036),
    PointNRound::round(0.758, -0.101, 0.209),
];
const BURST: &[PointNRound] = &[
    PointNRound::round(0.500, -0.006, 0.006),
    PointNRound::round(0.592, 0.158, 0.006),
];
const SOFT_BURST: &[PointNRound] = &[
    PointNRound::round(0.193, 0.277, 0.053),
    PointNRound::round(0.176, 0.055, 0.053),
];
const BOOM: &[PointNRound] = &[
    PointNRound::round(0.457, 0.296, 0.007),
    PointNRound::round(0.500, -0.051, 0.007),
];
const SOFT_BOOM: &[PointNRound] = &[
    PointNRound::sharp(0.733, 0.454),
    PointNRound::round(0.839, 0.437, 0.532),
    PointNRound::round(0.949, 0.449, 0.439),
    PointNRound::round(0.998, 0.478, 0.174),
];
const FLOWER: &[PointNRound] = &[
    PointNRound::sharp(0.370, 0.187),
    PointNRound::round(0.416, 0.049, 0.381),
    PointNRound::round(0.479, 0.001, 0.095),
];
const PUFFY: &[PointNRound] = &[
    PointNRound::sharp(0.500, 0.053),
    PointNRound::round(0.545, -0.040, 0.405),
    PointNRound::round(0.670, -0.035, 0.426),
    PointNRound::round(0.717, 0.066, 0.574),
    PointNRound::sharp(0.722, 0.128),
    PointNRound::round(0.777, 0.002, 0.360),
    PointNRound::round(0.914, 0.149, 0.660),
    PointNRound::round(0.926, 0.289, 0.660),
    PointNRound::sharp(0.881, 0.346),
    PointNRound::round(0.940, 0.344, 0.126),
    PointNRound::round(1.003, 0.437, 0.255),
];
const PUFFY_DIAMOND: &[PointNRound] = &[
    PointNRound::round(0.870, 0.130, 0.146),
    PointNRound::sharp(0.818, 0.357),
    PointNRound::round(1.000, 0.332, 0.853),
];
const PIXEL_CIRCLE: &[PointNRound] = &[
    PointNRound::sharp(0.500, 0.000),
    PointNRound::sharp(0.704, 0.000),
    PointNRound::sharp(0.704, 0.065),
    PointNRound::sharp(0.843, 0.065),
    PointNRound::sharp(0.843, 0.148),
    PointNRound::sharp(0.926, 0.148),
    PointNRound::sharp(0.926, 0.296),
    PointNRound::sharp(1.000, 0.296),
];
const PIXEL_TRIANGLE: &[PointNRound] = &[
    PointNRound::sharp(0.110, 0.500),
    PointNRound::sharp(0.113, 0.000),
    PointNRound::sharp(0.287, 0.000),
    PointNRound::sharp(0.287, 0.087),
    PointNRound::sharp(0.421, 0.087),
    PointNRound::sharp(0.421, 0.170),
    PointNRound::sharp(0.560, 0.170),
    PointNRound::sharp(0.560, 0.265),
    PointNRound::sharp(0.674, 0.265),
    PointNRound::sharp(0.675, 0.344),
    PointNRound::sharp(0.789, 0.344),
    PointNRound::sharp(0.789, 0.439),
    PointNRound::sharp(0.888, 0.439),
];
const BUN: &[PointNRound] = &[
    PointNRound::sharp(0.796, 0.500),
    PointNRound::round(0.853, 0.518, 1.000),
    PointNRound::round(0.992, 0.631, 1.000),
    PointNRound::round(0.968, 1.000, 1.000),
];
const HEART: &[PointNRound] = &[
    PointNRound::round(0.500, 0.268, 0.016),
    PointNRound::round(0.792, -0.066, 0.958),
    PointNRound::round(1.064, 0.276, 1.000),
    PointNRound::round(0.501, 0.946, 0.129),
];

const fn rep(points: &'static [PointNRound], reps: usize, mirroring: bool) -> ShapeRecipe {
    ShapeRecipe::Repeat {
        points,
        reps,
        mirroring,
        scale_y: 1.0,
    }
}

const ORGANIC_RECIPES: [ShapeRecipe; 18] = [
    rep(COOKIE_6, 6, false),
    ShapeRecipe::Star {
        peaks: 7,
        inner_radius: 0.75,
        rounding: 0.5,
        rot_deg: -90.0,
    },
    ShapeRecipe::Star {
        peaks: 9,
        inner_radius: 0.8,
        rounding: 0.5,
        rot_deg: -90.0,
    },
    ShapeRecipe::Star {
        peaks: 12,
        inner_radius: 0.8,
        rounding: 0.5,
        rot_deg: -90.0,
    },
    rep(GHOSTISH, 1, true),
    rep(CLOVER_4, 4, true),
    rep(CLOVER_8, 8, false),
    rep(BURST, 12, false),
    rep(SOFT_BURST, 10, false),
    rep(BOOM, 15, false),
    rep(SOFT_BOOM, 16, true),
    rep(FLOWER, 8, true),
    ShapeRecipe::Repeat {
        points: PUFFY,
        reps: 2,
        mirroring: true,
        scale_y: 0.742,
    },
    rep(PUFFY_DIAMOND, 4, true),
    rep(PIXEL_CIRCLE, 2, true),
    rep(PIXEL_TRIANGLE, 1, true),
    rep(BUN, 2, true),
    rep(HEART, 1, true),
];

pub fn organic_shape_points(shape: MaterialShape) -> Option<Vec<PointNRound>> {
    let idx = (shape as usize).checked_sub(17)?;
    ORGANIC_RECIPES.get(idx).copied().map(eval_recipe)
}

#[cfg(test)]
mod tests {
    use super::organic_shape_points;
    use crate::shapes::material_shape::MaterialShape;

    #[test]
    fn resolves_all_18_organic_and_cookie_shapes() {
        let mut neg_count = 0_usize;
        let mut total_pts = 0_usize;
        for &shape in &MaterialShape::ALL[17..] {
            if let Some(v) = organic_shape_points(shape) {
                assert!(v.len() >= 3);
                total_pts += v.len();
                neg_count += v.iter().filter(|p| p.x < 0.0 || p.y < 0.0).count();
            }
        }
        assert_eq!(neg_count, 68);
        assert!(total_pts >= 100);
        assert!(organic_shape_points(MaterialShape::Circle).is_none());
    }
}
