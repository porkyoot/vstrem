//! Pure world-space avatar bounding volume and humanoid landmark heights (`AvatarBounds`).

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Reference humanoid height in meters used to scale gizmos and pedestals proportionally.
const REFERENCE_HUMANOID_HEIGHT_M: f32 = 1.60;

/// Validated world-space axis-aligned bounding box and humanoid landmark heights for a loaded VRM.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AvatarBounds {
    /// Minimum bind-pose world-space corner `[x, y, z]` in meters.
    pub min: Vec3,
    /// Maximum bind-pose world-space corner `[x, y, z]` in meters.
    pub max: Vec3,
    /// World-space head/eye focus height in meters.
    pub head_y: f32,
    /// World-space hips/pelvis height in meters.
    pub hips_y: f32,
}

impl AvatarBounds {
    /// Constructs a sanitized [`AvatarBounds`], returning `None` if coordinates are non-finite
    /// or total height is degenerate (`<= 0.05m`).
    #[must_use]
    pub fn sanitized(a: Vec3, b: Vec3, head_y: f32, hips_y: f32) -> Option<Self> {
        if !a.is_finite() || !b.is_finite() {
            return None;
        }
        let min = a.min(b);
        let max = a.max(b);
        let span_y = max.y - min.y;
        if span_y <= 0.05 {
            return None;
        }
        let safe_hips = if hips_y.is_finite() {
            hips_y.clamp(min.y, max.y)
        } else {
            span_y.mul_add(0.52, min.y)
        };
        let safe_head = if head_y.is_finite() {
            head_y.clamp(safe_hips, max.y)
        } else {
            span_y.mul_add(0.84, min.y).max(safe_hips)
        };
        Some(Self {
            min,
            max,
            head_y: safe_head,
            hips_y: safe_hips,
        })
    }

    /// Total avatar height (`max.y - min.y`) in meters (`>= 0.05`).
    #[must_use]
    pub const fn height(self) -> f32 {
        (self.max.y - self.min.y).max(0.05)
    }

    /// Total avatar horizontal width (`max.x - min.x`) in meters (`>= 0.05`).
    #[must_use]
    pub const fn width(self) -> f32 {
        (self.max.x - self.min.x).max(0.05)
    }

    /// Total avatar depth (`max.z - min.z`) in meters (`>= 0.05`).
    #[must_use]
    pub const fn depth(self) -> f32 {
        (self.max.z - self.min.z).max(0.05)
    }

    /// Ground / lowest foot elevation (`min.y`) in meters.
    #[must_use]
    pub const fn foot_y(self) -> f32 {
        self.min.y
    }

    /// Highest crown / ear / hat elevation (`max.y`) in meters.
    #[must_use]
    pub const fn top_y(self) -> f32 {
        self.max.y
    }

    /// Geometric center `(min + max) * 0.5` in world space.
    #[must_use]
    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    /// Horizontal bounding radius in the XZ plane in meters.
    #[must_use]
    pub fn horizontal_radius(self) -> f32 {
        0.5 * self.width().hypot(self.depth())
    }

    /// Proportional scale factor relative to a `1.60m` reference humanoid, clamped to `[0.25, 4.0]`.
    #[must_use]
    pub const fn scale_factor(self) -> f32 {
        (self.height() / REFERENCE_HUMANOID_HEIGHT_M).clamp(0.25, 4.0)
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::AvatarBounds;

    #[test]
    fn sanitizes_bounds_rejects_degenerate_and_computes_metrics() {
        assert_eq!(
            AvatarBounds::sanitized(Vec3::NAN, Vec3::ONE, 1.0, 0.5),
            None
        );
        assert_eq!(
            AvatarBounds::sanitized(Vec3::ZERO, Vec3::new(1.0, 0.02, 1.0), 0.01, 0.01),
            None
        );

        let b = AvatarBounds::sanitized(
            Vec3::new(0.3, 1.6, 0.2),
            Vec3::new(-0.3, 0.0, -0.2),
            1.38,
            0.85,
        );
        assert!(b.is_some());
        if let Some(bounds) = b {
            assert!((bounds.height() - 1.6).abs() < 1e-5);
            assert!((bounds.width() - 0.6).abs() < 1e-5);
            assert!((bounds.depth() - 0.4).abs() < 1e-5);
            assert!((bounds.foot_y()).abs() < 1e-5);
            assert!((bounds.top_y() - 1.6).abs() < 1e-5);
            assert!((bounds.center().y - 0.8).abs() < 1e-5);
            assert!(bounds.horizontal_radius() > 0.35);
            assert!((bounds.scale_factor() - 1.0).abs() < 1e-5);
        }

        let fallback = AvatarBounds::sanitized(
            Vec3::new(-0.2, 0.0, -0.1),
            Vec3::new(0.2, 1.0, 0.1),
            f32::NAN,
            f32::NAN,
        );
        assert!(fallback.is_some_and(|f| f.head_y > f.hips_y && f.hips_y > 0.4));
    }
}
