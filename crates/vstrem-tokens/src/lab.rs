//! CIELAB `L*a*b*` algebraic color primitive and sRGB conversion.

use core::fmt;
use palette::{FromColor, Lab, Srgb};
use serde::{Deserialize, Serialize};

/// Error returned when constructing an invalid visual token.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenError {
    /// One or more CIELAB channels are `NaN` or infinite.
    NonFiniteChannel,
    /// CIELAB lightness `L*` is outside the canonical `[0.0, 100.0]` range.
    LightnessOutOfRange(f32),
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteChannel => f.write_str("CIELAB channel must be finite"),
            Self::LightnessOutOfRange(l) => {
                write!(f, "CIELAB lightness L*={l} is outside [0.0, 100.0]")
            }
        }
    }
}

impl std::error::Error for TokenError {}

/// 8-bit sRGB color triplet derived exclusively from CIELAB `L*a*b*` tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Srgb8 {
    /// Red channel in `0..=255`.
    pub r: u8,
    /// Green channel in `0..=255`.
    pub g: u8,
    /// Blue channel in `0..=255`.
    pub b: u8,
}

impl Srgb8 {
    /// Creates a new 8-bit sRGB color triplet.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// Perceptually uniform CIELAB `L*a*b*` (D65) color token.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LabColor {
    l: f32,
    a: f32,
    b: f32,
}

impl LabColor {
    /// Constructs a validated CIELAB `L*a*b*` color.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError::NonFiniteChannel`] if any channel is `NaN` or infinite,
    /// or [`TokenError::LightnessOutOfRange`] if `l` is outside `0.0..=100.0`.
    pub fn new(l: f32, a: f32, b: f32) -> Result<Self, TokenError> {
        if !l.is_finite() || !a.is_finite() || !b.is_finite() {
            return Err(TokenError::NonFiniteChannel);
        }
        if !(0.0..=100.0).contains(&l) {
            return Err(TokenError::LightnessOutOfRange(l));
        }
        Ok(Self { l, a, b })
    }

    /// Internal constructor for canonical compile-time Solarized CIELAB constants.
    #[must_use]
    pub(crate) const fn from_canonical(l: f32, a: f32, b: f32) -> Self {
        Self { l, a, b }
    }

    /// Returns the CIELAB lightness channel `L*` in `[0.0, 100.0]`.
    #[must_use]
    pub const fn l(self) -> f32 {
        self.l
    }

    /// Returns the CIELAB green–red opponent channel `a*`.
    #[must_use]
    pub const fn a(self) -> f32 {
        self.a
    }

    /// Returns the CIELAB blue–yellow opponent channel `b*`.
    #[must_use]
    pub const fn b(self) -> f32 {
        self.b
    }

    /// Converts this CIELAB `L*a*b*` token into clamped 8-bit sRGB.
    #[must_use]
    pub fn to_srgb8(self) -> Srgb8 {
        let lab = Lab::new(self.l, self.a, self.b);
        let srgb: Srgb<f32> = Srgb::from_color(lab);
        let clamped = Srgb::new(
            srgb.red.clamp(0.0, 1.0),
            srgb.green.clamp(0.0, 1.0),
            srgb.blue.clamp(0.0, 1.0),
        );
        let encoded: Srgb<u8> = clamped.into_format();
        Srgb8::new(encoded.red, encoded.green, encoded.blue)
    }
}

#[cfg(test)]
mod tests {
    use super::{LabColor, Srgb8, TokenError};

    #[test]
    fn channels_round_trip_and_display_errors() -> Result<(), TokenError> {
        let color = LabColor::new(60.0, -20.0, 65.0)?;
        assert!((color.l() - 60.0).abs() < f32::EPSILON);
        assert!((color.a() - (-20.0)).abs() < f32::EPSILON);
        assert!((color.b() - 65.0).abs() < f32::EPSILON);

        assert_ne!(TokenError::NonFiniteChannel.to_string(), "");
        assert!(
            TokenError::LightnessOutOfRange(120.0)
                .to_string()
                .contains("120")
        );
        assert_eq!(
            LabColor::new(0.0, 0.0, 0.0)?.to_srgb8(),
            Srgb8::new(0, 0, 0)
        );
        assert_eq!(
            LabColor::new(100.0, 0.0, 0.0)?.to_srgb8(),
            Srgb8::new(255, 255, 255)
        );
        Ok(())
    }
}
