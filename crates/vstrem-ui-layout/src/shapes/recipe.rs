//! Declarative recipe evaluator for Material Design 3 Expressive shapes.

use super::rounded_polygon::{PointNRound, repeat_points, star_points, transform_points};

/// Data-driven construction recipe for a [`super::MaterialShape`].
#[derive(Clone, Copy)]
pub enum ShapeRecipe {
    Regular {
        sides: usize,
        radius: f32,
        rot_deg: f32,
        scale_y: f32,
    },
    Rect {
        w: f32,
        h: f32,
        radii: [f32; 4],
    },
    Star {
        peaks: usize,
        inner_radius: f32,
        rounding: f32,
        rot_deg: f32,
    },
    Raw(&'static [PointNRound]),
    Repeat {
        points: &'static [PointNRound],
        reps: usize,
        mirroring: bool,
        scale_y: f32,
    },
}

fn rect_points(w: f32, h: f32, r: [f32; 4]) -> Vec<PointNRound> {
    let (hx, hy) = (w * 0.5, h * 0.5);
    vec![
        PointNRound::round(0.5 + hx, 0.5 + hy, r[0]),
        PointNRound::round(0.5 - hx, 0.5 + hy, r[1]),
        PointNRound::round(0.5 - hx, 0.5 - hy, r[2]),
        PointNRound::round(0.5 + hx, 0.5 - hy, r[3]),
    ]
}

/// Evaluates a [`ShapeRecipe`] into raw [`PointNRound`] control vertices.
pub fn eval_recipe(recipe: ShapeRecipe) -> Vec<PointNRound> {
    match recipe {
        ShapeRecipe::Regular {
            sides,
            radius,
            rot_deg,
            scale_y,
        } => {
            let base = [PointNRound::round(1.0, 0.5, radius)];
            transform_points(&repeat_points(&base, sides, false), 1.0, scale_y, rot_deg)
        }
        ShapeRecipe::Rect { w, h, radii } => rect_points(w, h, radii),
        ShapeRecipe::Star {
            peaks,
            inner_radius,
            rounding,
            rot_deg,
        } => star_points(peaks, inner_radius, rounding, rot_deg),
        ShapeRecipe::Raw(pts) => pts.to_vec(),
        ShapeRecipe::Repeat {
            points,
            reps,
            mirroring,
            scale_y,
        } => {
            let repeated = repeat_points(points, reps, mirroring);
            if (scale_y - 1.0).abs() == 0.0 {
                repeated
            } else {
                transform_points(&repeated, 1.0, scale_y, 0.0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PointNRound, ShapeRecipe, eval_recipe};

    const RAW: &[PointNRound] = &[PointNRound::sharp(0.0, 0.0), PointNRound::sharp(1.0, 0.0)];

    #[test]
    fn evaluates_all_recipe_variants() {
        assert_eq!(
            eval_recipe(ShapeRecipe::Regular {
                sides: 4,
                radius: 0.2,
                rot_deg: 0.0,
                scale_y: 1.0,
            })
            .len(),
            4
        );
        let rect = eval_recipe(ShapeRecipe::Rect {
            w: 2.0,
            h: 1.0,
            radii: [0.1; 4],
        });
        assert_eq!(rect.len(), 4);
        assert!((rect[0].x - 1.5).abs() < 1e-5);
        assert!((rect[0].y - 1.0).abs() < 1e-5);
        assert!((rect[2].x + 0.5).abs() < 1e-5);
        assert!((rect[2].y - 0.0).abs() < 1e-5);

        assert_eq!(
            eval_recipe(ShapeRecipe::Star {
                peaks: 5,
                inner_radius: 0.5,
                rounding: 0.1,
                rot_deg: 0.0,
            })
            .len(),
            10
        );
        assert_eq!(eval_recipe(ShapeRecipe::Raw(RAW)).len(), 2);
        let scaled = eval_recipe(ShapeRecipe::Repeat {
            points: RAW,
            reps: 2,
            mirroring: false,
            scale_y: 0.5,
        });
        assert_eq!(scaled.len(), 4);
        assert!((scaled[0].y - 0.25).abs() < 1e-5);
        let unscaled = eval_recipe(ShapeRecipe::Repeat {
            points: RAW,
            reps: 2,
            mirroring: false,
            scale_y: 1.0,
        });
        assert!((unscaled[0].y - 0.0).abs() < 1e-5);
    }
}
