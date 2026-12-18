//! Official `AndroidX` `MaterialShapes.kt` definitions for geometric shapes (1..=17).

use super::material_shape::MaterialShape;
use super::recipe::{ShapeRecipe, eval_recipe};
use super::rounded_polygon::PointNRound;

const SLANTED: &[PointNRound] = &[
    PointNRound::round(0.926, 0.970, 0.189),
    PointNRound::round(-0.021, 0.967, 0.187),
];
const FAN: &[PointNRound] = &[
    PointNRound::round(1.004, 1.000, 0.148),
    PointNRound::round(0.000, 1.000, 0.151),
    PointNRound::round(0.000, -0.003, 0.148),
    PointNRound::round(0.978, 0.020, 0.803),
];
const ARROW: &[PointNRound] = &[
    PointNRound::round(0.500, 0.892, 0.313),
    PointNRound::round(-0.216, 1.050, 0.207),
    PointNRound::round(0.499, -0.160, 0.215),
    PointNRound::round(1.225, 1.060, 0.211),
];
const PILL: &[PointNRound] = &[
    PointNRound::round(0.961, 0.039, 0.426),
    PointNRound::sharp(1.001, 0.428),
    PointNRound::round(1.000, 0.609, 1.000),
];
const DIAMOND: &[PointNRound] = &[
    PointNRound::round(0.500, 1.096, 0.151),
    PointNRound::round(0.040, 0.500, 0.159),
];
const CLAM_SHELL: &[PointNRound] = &[
    PointNRound::round(0.171, 0.841, 0.159),
    PointNRound::round(-0.020, 0.500, 0.140),
    PointNRound::round(0.170, 0.159, 0.159),
];
const PENTAGON: &[PointNRound] = &[
    PointNRound::round(0.500, -0.009, 0.172),
    PointNRound::round(1.030, 0.365, 0.164),
    PointNRound::round(0.828, 0.970, 0.169),
];
const GEM: &[PointNRound] = &[
    PointNRound::round(0.499, 1.023, 0.241),
    PointNRound::round(-0.005, 0.792, 0.208),
    PointNRound::round(0.073, 0.258, 0.228),
    PointNRound::round(0.433, 0.000, 0.491),
];
const VERY_SUNNY: &[PointNRound] = &[
    PointNRound::round(0.500, 1.080, 0.085),
    PointNRound::round(0.358, 0.843, 0.085),
];
const COOKIE_4: &[PointNRound] = &[
    PointNRound::round(1.237, 1.236, 0.258),
    PointNRound::round(0.500, 0.918, 0.233),
];

const GEOM_RECIPES: [ShapeRecipe; 17] = [
    ShapeRecipe::Regular {
        sides: 12,
        radius: 0.5,
        rot_deg: 0.0,
        scale_y: 1.0,
    },
    ShapeRecipe::Rect {
        w: 1.0,
        h: 1.0,
        radii: [0.3, 0.3, 0.3, 0.3],
    },
    ShapeRecipe::Repeat {
        points: SLANTED,
        reps: 2,
        mirroring: false,
        scale_y: 1.0,
    },
    ShapeRecipe::Rect {
        w: 1.0,
        h: 1.0,
        radii: [0.2, 0.2, 1.0, 1.0],
    },
    ShapeRecipe::Raw(FAN),
    ShapeRecipe::Raw(ARROW),
    ShapeRecipe::Rect {
        w: 1.6,
        h: 1.0,
        radii: [0.2, 0.2, 1.0, 1.0],
    },
    ShapeRecipe::Regular {
        sides: 12,
        radius: 0.5,
        rot_deg: -45.0,
        scale_y: 0.64,
    },
    ShapeRecipe::Repeat {
        points: PILL,
        reps: 2,
        mirroring: true,
        scale_y: 1.0,
    },
    ShapeRecipe::Regular {
        sides: 3,
        radius: 0.2,
        rot_deg: -90.0,
        scale_y: 1.0,
    },
    ShapeRecipe::Repeat {
        points: DIAMOND,
        reps: 2,
        mirroring: false,
        scale_y: 1.0,
    },
    ShapeRecipe::Repeat {
        points: CLAM_SHELL,
        reps: 2,
        mirroring: false,
        scale_y: 1.0,
    },
    ShapeRecipe::Repeat {
        points: PENTAGON,
        reps: 1,
        mirroring: true,
        scale_y: 1.0,
    },
    ShapeRecipe::Repeat {
        points: GEM,
        reps: 1,
        mirroring: true,
        scale_y: 1.0,
    },
    ShapeRecipe::Star {
        peaks: 8,
        inner_radius: 0.8,
        rounding: 0.15,
        rot_deg: 0.0,
    },
    ShapeRecipe::Repeat {
        points: VERY_SUNNY,
        reps: 8,
        mirroring: false,
        scale_y: 1.0,
    },
    ShapeRecipe::Repeat {
        points: COOKIE_4,
        reps: 4,
        mirroring: false,
        scale_y: 1.0,
    },
];

pub fn geometric_shape_points(shape: MaterialShape) -> Option<Vec<PointNRound>> {
    GEOM_RECIPES.get(shape as usize).copied().map(eval_recipe)
}

#[cfg(test)]
mod tests {
    use super::geometric_shape_points;
    use crate::shapes::material_shape::MaterialShape;

    #[test]
    fn resolves_all_17_geometric_shapes() {
        let mut neg_count = 0_usize;
        let mut weighted_sum = 0.0_f32;
        for &shape in &MaterialShape::ALL[..17] {
            let pts = geometric_shape_points(shape);
            assert!(pts.as_ref().is_some_and(|v| v.len() >= 3));
            if let Some(v) = pts {
                neg_count += v.iter().filter(|p| p.x < 0.0 || p.y < 0.0).count();
                weighted_sum += v
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        (f32::from(u16::try_from(i).unwrap_or(0)) + 1.0)
                            * f32::mul_add(p.y, 0.7, p.x * 1.3)
                    })
                    .sum::<f32>();
            }
        }
        assert_eq!(neg_count, 30);
        assert!(
            (weighted_sum - 609.454_35).abs() < 1e-2,
            "sum={weighted_sum}"
        );
        assert!(geometric_shape_points(MaterialShape::Heart).is_none());
    }
}
