//! Validated unit quaternion newtype (`UnitQuat`) with finite, unit-norm guarantees.

use glam::Quat;
use serde::{Deserialize, Serialize};

use super::error::DomainError;

/// Finite, unit-length quaternion (`Default = IDENTITY`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Quat")]
pub struct UnitQuat(Quat);

impl TryFrom<Quat> for UnitQuat {
    type Error = DomainError;

    fn try_from(value: Quat) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl UnitQuat {
    /// Identity rotation `(0, 0, 0, 1)`.
    pub const IDENTITY: Self = Self(Quat::IDENTITY);
    /// Minimum squared norm below which a quaternion is treated as degenerate.
    pub const EPS_SQ: f32 = 1.0 / 1_048_576.0;
    /// Maximum allowed deviation of `length_squared()` from `1.0` for `try_from` / `new`.
    const UNIT_NORM_TOL: f32 = 1e-3;

    /// Constructs a validated [`UnitQuat`], requiring finiteness and unit norm.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::NonFinite`] if any component is `NaN`/infinite, or
    /// [`DomainError::OutOfRange`] if `value.length_squared()` is not within `1.0 ± 1e-3`.
    pub fn new(value: Quat) -> Result<Self, DomainError> {
        if !value.is_finite() {
            return Err(DomainError::NonFinite("UnitQuat"));
        }
        let len_sq = value.length_squared();
        if (len_sq - 1.0).abs() > Self::UNIT_NORM_TOL {
            return Err(DomainError::OutOfRange {
                field: "UnitQuat",
                value: len_sq,
            });
        }
        Ok(Self(value.normalize()))
    }

    /// Sanitizes an arbitrary [`Quat`] into a valid [`UnitQuat`], falling back to `IDENTITY`
    /// if non-finite or near-zero.
    #[must_use]
    pub fn sanitized(value: Quat) -> Self {
        if value.is_finite() && value.length_squared() > Self::EPS_SQ {
            Self(value.normalize())
        } else {
            Self::IDENTITY
        }
    }

    /// Returns the underlying normalized [`Quat`].
    #[must_use]
    pub const fn get(self) -> Quat {
        self.0
    }
}

impl Default for UnitQuat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[cfg(test)]
mod tests {
    use glam::Quat;

    use super::UnitQuat;
    use crate::error::DomainError;

    #[test]
    fn validates_unit_norm_and_sanitizes_degenerate_quaternions() -> Result<(), DomainError> {
        assert_eq!(UnitQuat::default(), UnitQuat::IDENTITY);
        assert!(UnitQuat::new(Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0)).is_err());
        assert!(UnitQuat::new(Quat::from_xyzw(0.0, 0.0, 0.0, 0.0)).is_err());
        assert!(UnitQuat::new(Quat::from_xyzw(2.0, 0.0, 0.0, 0.0)).is_err());

        let valid = UnitQuat::try_from(Quat::from_rotation_y(0.5))?;
        assert_ne!(valid, UnitQuat::IDENTITY);
        assert!(valid.get().is_normalized());

        assert_eq!(
            UnitQuat::sanitized(Quat::from_xyzw(f32::INFINITY, 0.0, 0.0, 0.0)),
            UnitQuat::IDENTITY
        );
        assert_eq!(
            UnitQuat::sanitized(Quat::from_xyzw(1.0 / 1024.0, 0.0, 0.0, 0.0)),
            UnitQuat::IDENTITY
        );
        let small_valid = UnitQuat::sanitized(Quat::from_xyzw(0.01, 0.0, 0.0, 0.0));
        assert_ne!(small_valid, UnitQuat::IDENTITY);
        assert!(small_valid.get().is_normalized());
        assert!(
            UnitQuat::sanitized(Quat::from_xyzw(0.0, 2.0, 0.0, 0.0))
                .get()
                .is_normalized()
        );
        Ok(())
    }
}
