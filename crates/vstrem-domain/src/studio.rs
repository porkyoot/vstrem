//! Factorized studio domain types: `SphericalDirection`, Ghost-Thresholds, `SpringBones` & Bone Symmetry.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::primitives::UnitFloat;
pub use super::shader::MToonShaderParams;
pub use super::tracking::{GazeMode, OscChannelMask, TrackingTuning};
use super::vrm::HumanoidBone;

/// Shared 3D orbital direction `(azimuth_rad, elevation_rad)` reused across Camera, Wind, Light & Particles.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SphericalDirection {
    /// Horizontal azimuth angle wrapped to `[-PI, PI]` radians.
    pub azimuth_rad: f32,
    /// Vertical elevation angle clamped to `[-PI/2, PI/2]` radians.
    pub elevation_rad: f32,
}

impl SphericalDirection {
    /// Constructs a sanitized [`SphericalDirection`], mapping non-finite angles to `0.0`.
    #[must_use]
    pub fn new(azimuth_rad: f32, elevation_rad: f32) -> Self {
        let az = if azimuth_rad.is_finite() {
            (azimuth_rad + PI).rem_euclid(TAU) - PI
        } else {
            0.0
        };
        let el = if elevation_rad.is_finite() {
            elevation_rad.clamp(-FRAC_PI_2, FRAC_PI_2)
        } else {
            0.0
        };
        Self {
            azimuth_rad: az,
            elevation_rad: el,
        }
    }

    /// Converts spherical coordinates into a unit-length 3D direction vector.
    #[must_use]
    pub fn to_unit_vec3(self) -> Vec3 {
        let (sin_el, cos_el) = self.elevation_rad.sin_cos();
        let (sin_az, cos_az) = self.azimuth_rad.sin_cos();
        Vec3::new(cos_el * sin_az, sin_el, cos_el * cos_az)
    }

    /// Converts a 3D direction vector into sanitized spherical coordinates `(azimuth, elevation)`.
    #[must_use]
    pub fn from_vec3(v: Vec3) -> Self {
        let unit = v.normalize_or_zero();
        if unit == Vec3::ZERO {
            return Self::default();
        }
        Self::new(unit.x.atan2(unit.z), unit.y.clamp(-1.0, 1.0).asin())
    }
}

/// Mathematical trigger operator for Ghost-Threshold comparator sliders (`≥` vs `≤`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThresholdComparator {
    /// Fires when `live_value >= threshold` (`≥`).
    #[default]
    GreaterOrEqual,
    /// Fires when `live_value <= threshold` (`≤`).
    LessOrEqual,
}

impl ThresholdComparator {
    /// Toggles between `≥` and `≤`.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::GreaterOrEqual => Self::LessOrEqual,
            Self::LessOrEqual => Self::GreaterOrEqual,
        }
    }

    /// Evaluates whether `live_value` satisfies this comparator against `threshold`.
    #[must_use]
    pub fn triggers(self, live_value: UnitFloat, threshold: UnitFloat) -> bool {
        match self {
            Self::GreaterOrEqual => live_value.get() >= threshold.get(),
            Self::LessOrEqual => live_value.get() <= threshold.get(),
        }
    }
}

/// Ghost-Threshold calibration rule for an expression trigger (`screen-06`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GhostThreshold {
    /// Trigger comparison operator (`≥` or `≤`).
    pub comparator: ThresholdComparator,
    /// Interactive threshold trigger point in `[0.0, 1.0]`.
    pub threshold: UnitFloat,
    /// Suppresses automatic blinking while this expression is triggered.
    pub disable_blink_while_active: bool,
}

impl GhostThreshold {
    /// Returns `true` when the live tracking value activates this threshold rule.
    #[must_use]
    pub fn is_triggered(self, live_value: UnitFloat) -> bool {
        self.comparator.triggers(live_value, self.threshold)
    }
}

/// Dynamic `SpringBone` physics group parameters (`screen-05`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpringBoneGroup {
    /// Group identifier (e.g. Hair, Ears, Cape).
    pub name: String,
    /// Spring stiffness (raideur) in `[0.0, 1.0]`.
    pub stiffness: UnitFloat,
    /// Spring damping (amortissement) in `[0.0, 1.0]`.
    pub damping: UnitFloat,
    /// Gravity influence in `[0.0, 1.0]`.
    pub gravity: UnitFloat,
    /// Whether Studio Wind forces affect this group.
    pub affected_by_wind: bool,
}

/// Symmetric 3D humanoid bone Euler rotation offset (`screen-04`, `L <-> R` mirror).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SymmetricBoneOffset {
    /// Target humanoid bone.
    pub bone: HumanoidBone,
    /// Local Euler XYZ rotation offset in radians (`Base + Offset`).
    pub euler_offset_rad: Vec3,
    /// Whether edits mirror symmetrically across the sagittal `L <-> R` plane.
    pub mirror_symmetry: bool,
}

impl SymmetricBoneOffset {
    /// Returns the sagittal-plane mirrored Euler offset (`X` preserved, `Y` & `Z` negated).
    #[must_use]
    pub const fn mirrored_euler_rad(self) -> Vec3 {
        Vec3::new(
            self.euler_offset_rad.x,
            -self.euler_offset_rad.y,
            -self.euler_offset_rad.z,
        )
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};

    use glam::Vec3;

    use super::{GhostThreshold, SphericalDirection, SymmetricBoneOffset, ThresholdComparator};
    use crate::primitives::UnitFloat;
    use crate::vrm::HumanoidBone;

    #[test]
    fn spherical_direction_sanitizes_and_produces_unit_vectors() {
        let forward = SphericalDirection::new(0.0, 0.0);
        assert!((forward.to_unit_vec3() - Vec3::Z).length() < 1e-5);

        let right = SphericalDirection::new(FRAC_PI_2, 0.0);
        assert!((right.to_unit_vec3() - Vec3::X).length() < 1e-5);

        let up = SphericalDirection::new(0.0, 10.0);
        assert!((up.elevation_rad - FRAC_PI_2).abs() < 1e-5);
        assert!((up.to_unit_vec3() - Vec3::Y).length() < 1e-5);

        let wrapped = SphericalDirection::new(TAU + 0.5, -10.0);
        assert!((wrapped.azimuth_rad - 0.5).abs() < 1e-5);
        assert!((wrapped.elevation_rad + FRAC_PI_2).abs() < 1e-5);

        let wrapped_neg = SphericalDirection::new(-PI - 0.25, 0.0);
        assert!((wrapped_neg.azimuth_rad - (PI - 0.25)).abs() < 1e-5);

        let bad = SphericalDirection::new(f32::NAN, f32::INFINITY);
        assert!((bad.azimuth_rad).abs() < f32::EPSILON);
        assert!((bad.elevation_rad).abs() < f32::EPSILON);

        let rt = SphericalDirection::new(-0.8, 0.45);
        let back = SphericalDirection::from_vec3(rt.to_unit_vec3());
        assert!((back.azimuth_rad - rt.azimuth_rad).abs() < 1e-5);
        assert!((back.elevation_rad - rt.elevation_rad).abs() < 1e-5);
        assert_eq!(
            SphericalDirection::from_vec3(Vec3::ZERO),
            SphericalDirection::default()
        );
        assert_eq!(
            SphericalDirection::from_vec3(Vec3::NAN),
            SphericalDirection::default()
        );
    }

    #[test]
    fn ghost_threshold_and_bone_symmetry_work() {
        assert_eq!(
            ThresholdComparator::GreaterOrEqual.toggle(),
            ThresholdComparator::LessOrEqual
        );
        assert_eq!(
            ThresholdComparator::LessOrEqual.toggle(),
            ThresholdComparator::GreaterOrEqual
        );

        let ge = GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(0.5),
            disable_blink_while_active: true,
        };
        assert!(ge.is_triggered(UnitFloat::clamped(0.5)));
        assert!(ge.is_triggered(UnitFloat::clamped(0.8)));
        assert!(!ge.is_triggered(UnitFloat::clamped(0.49)));

        let le = GhostThreshold {
            comparator: ThresholdComparator::LessOrEqual,
            threshold: UnitFloat::clamped(0.5),
            disable_blink_while_active: false,
        };
        assert!(le.is_triggered(UnitFloat::clamped(0.5)));
        assert!(le.is_triggered(UnitFloat::clamped(0.2)));
        assert!(!le.is_triggered(UnitFloat::clamped(0.51)));

        let bone = SymmetricBoneOffset {
            bone: HumanoidBone::LeftUpperArm,
            euler_offset_rad: Vec3::new(0.2, 0.4, -0.6),
            mirror_symmetry: true,
        };
        assert_eq!(bone.mirrored_euler_rad(), Vec3::new(0.2, -0.4, 0.6));
    }
}
