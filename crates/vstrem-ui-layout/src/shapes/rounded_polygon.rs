//! Pure `RoundedPolygon` vertex-rounding, radial repetition, and `[0, 1]` normalization engine.

use std::f32::consts::{PI, TAU};

/// Vertex with per-corner rounding radius (`0.0` = sharp pixel corner, `> 0.0` = rounded arc).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointNRound {
    /// Vertex X coordinate.
    pub x: f32,
    /// Vertex Y coordinate.
    pub y: f32,
    /// Corner rounding radius (relative to unit polygon scale).
    pub radius: f32,
}

impl PointNRound {
    /// Constructs a sharp (unrounded) vertex.
    #[must_use]
    pub const fn sharp(x: f32, y: f32) -> Self {
        Self { x, y, radius: 0.0 }
    }

    /// Constructs a rounded vertex with `radius`.
    #[must_use]
    pub const fn round(x: f32, y: f32, radius: f32) -> Self {
        Self { x, y, radius }
    }
}

/// Repeats `points` around `(0.5, 0.5)` with `reps` rotational symmetry (and optional mirroring).
#[must_use]
pub fn repeat_points(points: &[PointNRound], reps: usize, mirroring: bool) -> Vec<PointNRound> {
    if points.is_empty() || reps == 0 {
        return Vec::new();
    }
    if mirroring {
        repeat_mirrored(points, reps)
    } else {
        repeat_rotational(points, reps)
    }
}

fn repeat_rotational(points: &[PointNRound], reps: usize) -> Vec<PointNRound> {
    let n = points.len();
    let step = TAU / f32::from(u16::try_from(reps).unwrap_or(1));
    let mut out = Vec::with_capacity(n * reps);
    for r in 0..reps {
        let angle = step * f32::from(u16::try_from(r).unwrap_or(0));
        let (s, c) = angle.sin_cos();
        for pt in points {
            let dx = pt.x - 0.5;
            let dy = pt.y - 0.5;
            out.push(PointNRound {
                x: dx.mul_add(c, -dy * s) + 0.5,
                y: dx.mul_add(s, dy * c) + 0.5,
                radius: pt.radius,
            });
        }
    }
    out
}

struct PolarPoint {
    angle: f32,
    dist: f32,
    radius: f32,
}

fn push_mirrored_section(
    polar: &[PolarPoint],
    step_idx: usize,
    section: f32,
    out: &mut Vec<PointNRound>,
) {
    let even = step_idx.is_multiple_of(2);
    let base = section * f32::from(u16::try_from(step_idx).unwrap_or(0));
    let count = polar.len();
    for idx in 0..count {
        let pos = if even { idx } else { count - 1 - idx };
        if pos == 0 && !even {
            continue;
        }
        let angle = if even {
            base + polar[pos].angle
        } else {
            2.0_f32.mul_add(polar[0].angle, base + section - polar[pos].angle)
        };
        let (sin_a, cos_a) = angle.sin_cos();
        out.push(PointNRound {
            x: polar[pos].dist.mul_add(cos_a, 0.5),
            y: polar[pos].dist.mul_add(sin_a, 0.5),
            radius: polar[pos].radius,
        });
    }
}

fn repeat_mirrored(points: &[PointNRound], reps: usize) -> Vec<PointNRound> {
    let polar: Vec<PolarPoint> = points
        .iter()
        .map(|p| PolarPoint {
            angle: (p.y - 0.5).atan2(p.x - 0.5),
            dist: (p.x - 0.5).hypot(p.y - 0.5),
            radius: p.radius,
        })
        .collect();
    let actual_reps = reps * 2;
    let section = TAU / f32::from(u16::try_from(actual_reps).unwrap_or(1));
    let mut out = Vec::with_capacity(points.len() * actual_reps);
    for step_idx in 0..actual_reps {
        push_mirrored_section(&polar, step_idx, section, &mut out);
    }
    out
}

/// Builds a regular star polygon with `num_peaks` alternating outer (`1.0`) and `inner_radius` vertices.
#[must_use]
pub fn star_points(
    num_peaks: usize,
    inner_radius: f32,
    rounding: f32,
    rot_deg: f32,
) -> Vec<PointNRound> {
    let total = num_peaks * 2;
    let step = TAU / f32::from(u16::try_from(total).unwrap_or(1));
    let rot = rot_deg * (PI / 180.0);
    (0..total)
        .map(|i| {
            let rad = if i.is_multiple_of(2) {
                1.0
            } else {
                inner_radius
            };
            let a = step.mul_add(f32::from(u16::try_from(i).unwrap_or(0)), rot);
            let (s, c) = a.sin_cos();
            PointNRound::round(rad.mul_add(c, 0.5), rad.mul_add(s, 0.5), rounding)
        })
        .collect()
}

/// Applies non-uniform scale `(sx, sy)` and rotation `rot_deg` around `(0.5, 0.5)`.
#[must_use]
pub fn transform_points(
    points: &[PointNRound],
    sx: f32,
    sy: f32,
    rot_deg: f32,
) -> Vec<PointNRound> {
    let (s, c) = (rot_deg * (PI / 180.0)).sin_cos();
    points
        .iter()
        .map(|p| {
            let dx = (p.x - 0.5) * sx;
            let dy = (p.y - 0.5) * sy;
            PointNRound {
                x: dx.mul_add(c, -dy * s) + 0.5,
                y: dx.mul_add(s, dy * c) + 0.5,
                radius: p.radius,
            }
        })
        .collect()
}

/// Samples a closed, corner-rounded polygon into a normalized `[0.0, 1.0] x [0.0, 1.0]` polyline.
#[must_use]
pub fn sample_normalized_polygon(points: &[PointNRound]) -> Vec<[f32; 2]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let mut raw = Vec::with_capacity(n * 6);
    for i in 0..n {
        let prev = points[(i + n - 1) % n];
        let curr = points[i];
        let next = points[(i + 1) % n];
        append_rounded_corner(prev, curr, next, &mut raw);
    }
    normalize_polyline(&raw)
}

const CORNER_ARC_STEPS: u8 = 10;

fn append_rounded_corner(
    prev: PointNRound,
    curr: PointNRound,
    next: PointNRound,
    out: &mut Vec<[f32; 2]>,
) {
    let (v0x, v0y) = (prev.x - curr.x, prev.y - curr.y);
    let (v1x, v1y) = (next.x - curr.x, next.y - curr.y);
    let len0 = v0x.hypot(v0y);
    let len1 = v1x.hypot(v1y);
    if curr.radius <= 1e-4 || len0 < 1e-5 || len1 < 1e-5 {
        out.push([curr.x, curr.y]);
        return;
    }
    let (u0x, u0y) = (v0x / len0, v0y / len0);
    let (u1x, u1y) = (v1x / len1, v1y / len1);
    let dot = u0x.mul_add(u1x, u0y * u1y).clamp(-0.999, 0.999);
    let half_angle = dot.acos() * 0.5;
    let tan_half = half_angle.tan().max(0.05);
    let cut = (curr.radius / tan_half).min(len0.min(len1) * 0.48);
    let (sx, sy) = (u0x.mul_add(cut, curr.x), u0y.mul_add(cut, curr.y));
    let (ex, ey) = (u1x.mul_add(cut, curr.x), u1y.mul_add(cut, curr.y));
    for k in 0..=CORNER_ARC_STEPS {
        let t = f32::from(k) / f32::from(CORNER_ARC_STEPS);
        let omt = 1.0 - t;
        let x = (omt * omt).mul_add(sx, (2.0 * omt * t).mul_add(curr.x, t * t * ex));
        let y = (omt * omt).mul_add(sy, (2.0 * omt * t).mul_add(curr.y, t * t * ey));
        out.push([x, y]);
    }
}

fn normalize_polyline(pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
    for &[x, y] in pts {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    let span = (max_x - min_x).max(max_y - min_y).max(1e-5);
    let cx = f32::midpoint(min_x, max_x);
    let cy = f32::midpoint(min_y, max_y);
    pts.iter()
        .map(|&[x, y]| [(x - cx) / span + 0.5, (y - cy) / span + 0.5])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{repeat_points, sample_normalized_polygon, star_points};

    #[test]
    fn samples_normalized_polygon_within_unit_square() {
        assert_eq!(repeat_points(&[], 4, false).len(), 0);
        assert_eq!(sample_normalized_polygon(&[]).len(), 0);
        let star = star_points(8, 0.8, 0.15, 0.0);
        let poly = sample_normalized_polygon(&star);
        assert!(poly.len() > 20);
        for [x, y] in poly {
            assert!((0.0..=1.0001).contains(&x));
            assert!((0.0..=1.0001).contains(&y));
        }
    }
}
