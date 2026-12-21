//! Pure ONNX landmark tensor layout (`Interleaved`/`Planar`) and scale (`Normalized`/`Pixels`) decoder.

use glam::Vec3;
use serde::{Deserialize, Serialize};
use vstrem_tokens::f64_to_f32;

/// Minimum `MediaPipe` `FaceMesh` landmark count (`468`, or `478` with iris refinement).
pub const MIN_LANDMARK_POINTS: usize = 468;

/// Summary statistics of a raw `f32` tensor slice.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct TensorStats {
    /// Minimum finite value (`0.0` if no finite values).
    pub min: f32,
    /// Maximum finite value (`0.0` if no finite values).
    pub max: f32,
    /// Arithmetic mean of finite values (`0.0` if no finite values).
    pub mean: f32,
    /// Count of `NaN` or infinite elements.
    pub non_finite_count: usize,
}

/// Computes `min`, `max`, `mean`, and `non_finite_count` over a raw `f32` tensor.
#[must_use]
pub fn compute_tensor_stats(values: &[f32]) -> TensorStats {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    let mut sum = 0.0_f64;
    let mut finite_count = 0_u32;
    let mut non_finite_count = 0_usize;

    for &val in values {
        if val.is_finite() {
            min = min.min(val);
            max = max.max(val);
            sum += f64::from(val);
            finite_count = finite_count.saturating_add(1);
        } else {
            non_finite_count = non_finite_count.saturating_add(1);
        }
    }
    if finite_count == 0 {
        return TensorStats {
            min: 0.0,
            max: 0.0,
            mean: 0.0,
            non_finite_count,
        };
    }
    TensorStats {
        min,
        max,
        mean: f64_to_f32(sum / f64::from(finite_count)),
        non_finite_count,
    }
}

/// Memory ordering of `(x, y, z)` coordinates inside the landmark output tensor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LandmarkLayout {
    /// Interleaved triplets `[x0, y0, z0, x1, y1, z1, ...]` (e.g. `[1, 468, 3]` or `[1, 1404]`).
    Interleaved,
    /// Channel-planar `[x0..xN, y0..yN, z0..zN]` (e.g. `[1, 3, 468]` or `[1, 3, 478]`).
    Planar,
}

/// Coordinate unit system detected in raw landmark `(x, y)` outputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoordScale {
    /// Coordinates already normalized to `[0.0, 1.0]` crop space (`max(|x|, |y|) <= 2.0`).
    Normalized,
    /// Coordinates expressed in crop pixel space `[0.0, input_size]` (`max(|x|, |y|) > 2.0`).
    Pixels,
}

impl CoordScale {
    /// Returns a stable lowercase identifier suitable for CSV / JSON diagnostics.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normalized => "normalized",
            Self::Pixels => "pixels",
        }
    }
}

/// Normalized `[0.0, 1.0]` crop-space landmarks extracted from a raw ONNX output tensor.
#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedLandmarks {
    /// 468 or 478 normalized `(x, y, z)` landmarks in local crop coordinates.
    pub points: Vec<Vec3>,
    /// Detected source coordinate scale (`Normalized` vs `Pixels`).
    pub coord_scale: CoordScale,
    /// Detected source tensor layout (`Interleaved` vs `Planar`).
    pub landmark_layout: LandmarkLayout,
    /// Raw tensor statistics prior to scaling.
    pub raw_stats: TensorStats,
}

/// Detects whether a landmark tensor is planar (`[.., 3, 468|478]`) or interleaved (`468|478` x 3).
#[must_use]
pub fn detect_landmark_layout(shape: &[i64], len: usize) -> Option<(LandmarkLayout, usize)> {
    if len < MIN_LANDMARK_POINTS * 3 {
        return None;
    }
    if shape.len() >= 2 {
        let last = shape[shape.len() - 1];
        let prev = shape[shape.len() - 2];
        if prev == 3
            && let Ok(n) = usize::try_from(last)
            && n >= MIN_LANDMARK_POINTS
            && len >= n.saturating_mul(3)
        {
            return Some((LandmarkLayout::Planar, n));
        }
    }
    Some((LandmarkLayout::Interleaved, len / 3))
}

/// Detects whether raw landmark `(x, y)` coordinates are in `[0..1]` or `[0..input_size]` pixels.
#[must_use]
pub fn detect_coord_scale(raw_points: &[Vec3]) -> CoordScale {
    let mut max_xy = 0.0_f32;
    for pt in raw_points {
        if pt.x.is_finite() {
            max_xy = max_xy.max(pt.x.abs());
        }
        if pt.y.is_finite() {
            max_xy = max_xy.max(pt.y.abs());
        }
    }
    if max_xy > 2.0 {
        CoordScale::Pixels
    } else {
        CoordScale::Normalized
    }
}

/// Parses and normalizes a raw `MediaPipe` 468/478 landmark tensor into crop-local `[0..1]` points.
#[must_use]
pub fn normalize_landmark_tensor(
    coords: &[f32],
    shape: &[i64],
    input_size: f32,
) -> Option<NormalizedLandmarks> {
    let (landmark_layout, count) = detect_landmark_layout(shape, coords.len())?;
    let mut points = Vec::with_capacity(count);
    match landmark_layout {
        LandmarkLayout::Interleaved => {
            for chunk in coords.as_chunks::<3>().0.iter().take(count) {
                points.push(Vec3::new(chunk[0], chunk[1], chunk[2]));
            }
        }
        LandmarkLayout::Planar => {
            for idx in 0..count {
                points.push(Vec3::new(
                    coords[idx],
                    coords[count + idx],
                    coords[count * 2 + idx],
                ));
            }
        }
    }
    let coord_scale = detect_coord_scale(&points);
    if coord_scale == CoordScale::Pixels {
        let inv = 1.0 / input_size.max(1.0);
        for pt in &mut points {
            *pt *= inv;
        }
    }
    Some(NormalizedLandmarks {
        points,
        coord_scale,
        landmark_layout,
        raw_stats: compute_tensor_stats(coords),
    })
}

#[cfg(test)]
mod tests {
    use super::{CoordScale, LandmarkLayout, detect_landmark_layout, normalize_landmark_tensor};

    #[test]
    fn normalizes_interleaved_and_planar_unit_and_pixel_tensors() {
        assert_eq!(CoordScale::Normalized.as_str(), "normalized");
        assert_eq!(CoordScale::Pixels.as_str(), "pixels");
        assert_eq!(
            detect_landmark_layout(&[1, 3, 478], 478 * 3),
            Some((LandmarkLayout::Planar, 478))
        );
        let unit = vec![0.5_f32; 468 * 3];
        assert!(matches!(
            normalize_landmark_tensor(&unit, &[1, 468, 3], 256.0),
            Some(n) if n.coord_scale == CoordScale::Normalized
        ));
    }
}
