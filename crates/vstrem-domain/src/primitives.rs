//! Bounded numeric invariants and explicit monotonic `DeltaTime`.

use serde::{Deserialize, Serialize};

use super::error::DomainError;

/// Finite floating-point value guaranteed to lie in `[0.0, 1.0]`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f32")]
pub struct UnitFloat(f32);

impl TryFrom<f32> for UnitFloat {
    type Error = DomainError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl UnitFloat {
    /// Lower bound `0.0`.
    pub const ZERO: Self = Self(0.0);
    /// Upper bound `1.0`.
    pub const ONE: Self = Self(1.0);

    /// Constructs a validated [`UnitFloat`] in `[0.0, 1.0]`.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::NonFinite`] if `value` is `NaN`/infinite, or
    /// [`DomainError::OutOfRange`] if `value` is outside `0.0..=1.0`.
    pub fn new(value: f32) -> Result<Self, DomainError> {
        if !value.is_finite() {
            return Err(DomainError::NonFinite("UnitFloat"));
        }
        if !(0.0..=1.0).contains(&value) {
            return Err(DomainError::OutOfRange {
                field: "UnitFloat",
                value,
            });
        }
        Ok(Self(value))
    }

    /// Clamps any finite value into `[0.0, 1.0]`, mapping non-finite values to `0.0`.
    #[must_use]
    pub const fn clamped(value: f32) -> Self {
        if value.is_finite() {
            Self(value.clamp(0.0, 1.0))
        } else {
            Self::ZERO
        }
    }

    /// Returns the underlying `f32` in `[0.0, 1.0]`.
    #[must_use]
    pub const fn get(self) -> f32 {
        self.0
    }
}

impl Default for UnitFloat {
    fn default() -> Self {
        Self::ZERO
    }
}

/// Finite floating-point value guaranteed to lie in `[-1.0, 1.0]`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f32")]
pub struct SignedUnitFloat(f32);

impl TryFrom<f32> for SignedUnitFloat {
    type Error = DomainError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl SignedUnitFloat {
    /// Neutral center value `0.0`.
    pub const ZERO: Self = Self(0.0);

    /// Constructs a validated [`SignedUnitFloat`] in `[-1.0, 1.0]`.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::NonFinite`] if `value` is `NaN`/infinite, or
    /// [`DomainError::OutOfRange`] if `value` is outside `-1.0..=1.0`.
    pub fn new(value: f32) -> Result<Self, DomainError> {
        if !value.is_finite() {
            return Err(DomainError::NonFinite("SignedUnitFloat"));
        }
        if !(-1.0..=1.0).contains(&value) {
            return Err(DomainError::OutOfRange {
                field: "SignedUnitFloat",
                value,
            });
        }
        Ok(Self(value))
    }

    /// Clamps any finite value into `[-1.0, 1.0]`, mapping non-finite values to `0.0`.
    #[must_use]
    pub const fn clamped(value: f32) -> Self {
        if value.is_finite() {
            Self(value.clamp(-1.0, 1.0))
        } else {
            Self::ZERO
        }
    }

    /// Returns the underlying `f32` in `[-1.0, 1.0]`.
    #[must_use]
    pub const fn get(self) -> f32 {
        self.0
    }
}

impl Default for SignedUnitFloat {
    fn default() -> Self {
        Self::ZERO
    }
}

/// Camera vertical field-of-view guaranteed to lie in `[10.0, 120.0]` degrees.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f32")]
pub struct FovDegrees(f32);

impl TryFrom<f32> for FovDegrees {
    type Error = DomainError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl FovDegrees {
    /// Minimum allowed vertical field of view (`10.0°`).
    pub const MIN: f32 = 10.0;
    /// Maximum allowed vertical field of view (`120.0°`).
    pub const MAX: f32 = 120.0;
    /// Default studio portrait camera field of view (`45.0°`).
    pub const DEFAULT: Self = Self(45.0);

    /// Constructs a validated [`FovDegrees`] in `[10.0, 120.0]`.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::NonFinite`] if `degrees` is `NaN`/infinite, or
    /// [`DomainError::OutOfRange`] if `degrees` is outside `10.0..=120.0`.
    pub fn new(degrees: f32) -> Result<Self, DomainError> {
        if !degrees.is_finite() {
            return Err(DomainError::NonFinite("FovDegrees"));
        }
        if !(Self::MIN..=Self::MAX).contains(&degrees) {
            return Err(DomainError::OutOfRange {
                field: "FovDegrees",
                value: degrees,
            });
        }
        Ok(Self(degrees))
    }

    /// Returns the field of view in degrees.
    #[must_use]
    pub const fn get(self) -> f32 {
        self.0
    }

    /// Converts the field of view into radians.
    #[must_use]
    pub const fn to_radians(self) -> f32 {
        self.0.to_radians()
    }
}

impl Default for FovDegrees {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Explicit monotonic frame delta time in seconds (`>= 0.0`, finite).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f32")]
pub struct DeltaTime(f32);

impl TryFrom<f32> for DeltaTime {
    type Error = DomainError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl DeltaTime {
    /// Constructs a validated non-negative [`DeltaTime`] in seconds.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::NonFinite`] if `seconds` is `NaN`/infinite, or
    /// [`DomainError::OutOfRange`] if `seconds < 0.0`.
    pub fn new(seconds: f32) -> Result<Self, DomainError> {
        if !seconds.is_finite() {
            return Err(DomainError::NonFinite("DeltaTime"));
        }
        if seconds < 0.0 {
            return Err(DomainError::OutOfRange {
                field: "DeltaTime",
                value: seconds,
            });
        }
        Ok(Self(seconds))
    }

    /// Returns the elapsed delta time in seconds.
    #[must_use]
    pub const fn seconds(self) -> f32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::{DeltaTime, FovDegrees, SignedUnitFloat, UnitFloat};
    use crate::error::DomainError;

    #[test]
    fn clamped_maps_non_finite_to_zero_and_defaults_match() -> Result<(), DomainError> {
        assert!((UnitFloat::clamped(f32::NAN).get()).abs() < f32::EPSILON);
        assert!((SignedUnitFloat::clamped(f32::INFINITY).get()).abs() < f32::EPSILON);
        assert_eq!(UnitFloat::default(), UnitFloat::ZERO);
        assert_eq!(SignedUnitFloat::default(), SignedUnitFloat::ZERO);
        assert_eq!(FovDegrees::default(), FovDegrees::DEFAULT);
        assert!((DeltaTime::new(0.0)?.seconds()).abs() < f32::EPSILON);
        assert!((UnitFloat::try_from(0.5)?.get() - 0.5).abs() < f32::EPSILON);
        assert!((SignedUnitFloat::try_from(-0.5)?.get() - (-0.5)).abs() < f32::EPSILON);
        assert!((FovDegrees::try_from(60.0)?.get() - 60.0).abs() < f32::EPSILON);
        assert!(FovDegrees::try_from(5.0).is_err());
        assert!((DeltaTime::try_from(0.1)?.seconds() - 0.1).abs() < f32::EPSILON);
        Ok(())
    }
}
