//! CIELAB `L*a*b*` algebraic color primitive, linear sRGB, and 8-bit sRGB conversions.

use palette::{FromColor, Lab, LinSrgb, Srgb};
use serde::{Deserialize, Serialize};

use super::error::TokenError;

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

/// Clamped linear sRGB color triplet in `[0.0, 1.0]` for `wgpu` lighting and WCAG luminance.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LinearSrgb {
    /// Linear red channel in `[0.0, 1.0]`.
    pub r: f32,
    /// Linear green channel in `[0.0, 1.0]`.
    pub g: f32,
    /// Linear blue channel in `[0.0, 1.0]`.
    pub b: f32,
}

impl LinearSrgb {
    /// Creates a clamped linear sRGB triplet in `[0.0, 1.0]`.
    #[must_use]
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self {
            r: r.clamp(0.0, 1.0),
            g: g.clamp(0.0, 1.0),
            b: b.clamp(0.0, 1.0),
        }
    }

    /// Computes WCAG 2.2 relative luminance `Y` in `[0.0, 1.0]`.
    #[must_use]
    pub fn relative_luminance(self) -> f32 {
        0.0722_f32.mul_add(self.b, 0.2126_f32.mul_add(self.r, 0.7152 * self.g))
    }

    /// Encodes this linear sRGB triplet into gamma-compressed 8-bit sRGB.
    #[must_use]
    pub fn to_srgb8(self) -> Srgb8 {
        let lin = LinSrgb::new(self.r, self.g, self.b);
        let encoded: Srgb<u8> = Srgb::from_linear(lin);
        Srgb8::new(encoded.red, encoded.green, encoded.blue)
    }
}

#[derive(Deserialize)]
struct RawLab {
    l: f32,
    a: f32,
    b: f32,
}

/// Perceptually uniform CIELAB `L*a*b*` (D65) color token.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawLab")]
pub struct LabColor {
    l: f32,
    a: f32,
    b: f32,
}

impl TryFrom<RawLab> for LabColor {
    type Error = TokenError;

    fn try_from(raw: RawLab) -> Result<Self, Self::Error> {
        Self::new(raw.l, raw.a, raw.b)
    }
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

    /// Converts an 8-bit sRGB pixel (e.g. from the screen-color sampler) into CIELAB D65.
    #[must_use]
    pub fn from_srgb8(srgb: Srgb8) -> Self {
        let float_srgb: Srgb<f32> = Srgb::new(srgb.r, srgb.g, srgb.b).into_format();
        let lab = Lab::from_color(float_srgb);
        Self {
            l: lab.l.clamp(0.0, 100.0),
            a: lab.a,
            b: lab.b,
        }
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

    /// Converts this CIELAB `L*a*b*` token into clamped linear sRGB in `[0.0, 1.0]`.
    #[must_use]
    pub fn to_linear_srgb(self) -> LinearSrgb {
        let lab = Lab::new(self.l, self.a, self.b);
        let lin: LinSrgb<f32> = LinSrgb::from_color(lab);
        LinearSrgb::new(lin.red, lin.green, lin.blue)
    }

    /// Converts this CIELAB `L*a*b*` token into clamped 8-bit sRGB via linear sRGB.
    #[must_use]
    pub fn to_srgb8(self) -> Srgb8 {
        self.to_linear_srgb().to_srgb8()
    }
}

/// Computes perceptual CIE76 Euclidean distance (`Delta E`) between two CIELAB colors.
#[must_use]
pub fn delta_e(lhs: LabColor, rhs: LabColor) -> f32 {
    let dl = lhs.l() - rhs.l();
    let da = lhs.a() - rhs.a();
    let db = lhs.b() - rhs.b();
    dl.mul_add(dl, da.mul_add(da, db * db)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{LabColor, LinearSrgb, Srgb8, TokenError, delta_e};

    #[test]
    fn channels_round_trip_and_clamp_linear_srgb() -> Result<(), TokenError> {
        let color = LabColor::new(60.0, -20.0, 65.0)?;
        assert!((color.l() - 60.0).abs() < f32::EPSILON);
        assert!((color.a() - (-20.0)).abs() < f32::EPSILON);
        assert!((color.b() - 65.0).abs() < f32::EPSILON);

        let other = LabColor::new(63.0, -16.0, 77.0)?;
        assert!((delta_e(color, other) - 13.0).abs() < 1e-5);

        let clamped = LinearSrgb::new(-0.5, 1.5, 0.5);
        assert!((clamped.r).abs() < f32::EPSILON);
        assert!((clamped.g - 1.0).abs() < f32::EPSILON);
        assert!((clamped.b - 0.5).abs() < f32::EPSILON);

        let back = LabColor::from_srgb8(Srgb8::new(42, 161, 152));
        assert!(back.l() > 50.0 && back.a() < -20.0);
        Ok(())
    }
}
