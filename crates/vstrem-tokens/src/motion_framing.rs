//! M3E expressive spring physics and camera framing aspect-ratio tokens.

use serde::{Deserialize, Serialize};

use super::error::TokenError;

/// Spring-damper physics specification supporting expressive overshoot or critical damping.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringSpec {
    /// Spring stiffness `k > 0`.
    pub stiffness: f32,
    /// Damping ratio `zeta > 0` (`< 1.0` allows overshoot, `>= 1.0` critically/over-damped).
    pub damping_ratio: f32,
    /// Whether this spring is permitted to overshoot (`false` requires `damping_ratio >= 1.0`).
    pub allow_overshoot: bool,
}

impl SpringSpec {
    pub(crate) fn validate(self) -> Result<(), TokenError> {
        if !self.stiffness.is_finite() || self.stiffness <= 0.0 {
            return Err(TokenError::InvalidDimension("stiffness"));
        }
        if !self.damping_ratio.is_finite() || self.damping_ratio <= 0.0 {
            return Err(TokenError::InvalidDimension("damping_ratio"));
        }
        if !self.allow_overshoot && self.damping_ratio < 1.0 {
            return Err(TokenError::InvalidDimension("allow_overshoot"));
        }
        Ok(())
    }
}

/// M3E expressive motion spring presets aligned with `DESIGN.md`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringTokens {
    /// Fast spatial transition spring (`420`, `0.76`, overshoot).
    pub spatial_spring_fast: SpringSpec,
    /// Default spatial layout spring (`320`, `0.80`, overshoot).
    pub spatial_spring_default: SpringSpec,
    /// Critically damped color/opacity/shape effect spring (`500`, `1.0`, no overshoot).
    pub effects_spring_critically_damped: SpringSpec,
}

impl SpringTokens {
    pub(crate) fn validate(self) -> Result<(), TokenError> {
        self.spatial_spring_fast.validate()?;
        self.spatial_spring_default.validate()?;
        self.effects_spring_critically_damped.validate()
    }
}

/// Camera framing aspect ratio expressed as positive integer `width:height`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AspectRatioSpec {
    /// Horizontal ratio component (`> 0`).
    pub width: u16,
    /// Vertical ratio component (`> 0`).
    pub height: u16,
}

impl AspectRatioSpec {
    /// Returns the floating-point width-to-height ratio.
    #[must_use]
    pub fn ratio(self) -> f32 {
        f32::from(self.width) / f32::from(self.height)
    }

    pub(crate) const fn validate(self) -> Result<(), TokenError> {
        if self.width == 0 || self.height == 0 {
            return Err(TokenError::InvalidDimension("aspect_ratio"));
        }
        Ok(())
    }
}

/// Canonical 5-stop camera framing aspect ratio presets (`21:9` .. `9:16`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AspectRatioTokens {
    /// Ultrawide `21:9` cinema framing.
    pub ultrawide_21_9: AspectRatioSpec,
    /// Standard `16:9` widescreen broadcast framing.
    pub widescreen_16_9: AspectRatioSpec,
    /// Classic `4:3` framing.
    pub classic_4_3: AspectRatioSpec,
    /// Square `1:1` avatar framing.
    pub square_1_1: AspectRatioSpec,
    /// Vertical `9:16` Shorts/TikTok framing.
    pub vertical_9_16: AspectRatioSpec,
}

impl AspectRatioTokens {
    pub(crate) fn validate(self) -> Result<(), TokenError> {
        self.ultrawide_21_9.validate()?;
        self.widescreen_16_9.validate()?;
        self.classic_4_3.validate()?;
        self.square_1_1.validate()?;
        self.vertical_9_16.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::{AspectRatioSpec, AspectRatioTokens, SpringSpec};
    use crate::error::TokenError;

    #[test]
    fn validates_spring_spec_invariants() -> Result<(), TokenError> {
        SpringSpec {
            stiffness: 420.0,
            damping_ratio: 0.76,
            allow_overshoot: true,
        }
        .validate()?;
        SpringSpec {
            stiffness: 500.0,
            damping_ratio: 1.0,
            allow_overshoot: false,
        }
        .validate()?;
        assert_eq!(
            SpringSpec {
                stiffness: 0.0,
                damping_ratio: 1.0,
                allow_overshoot: false,
            }
            .validate(),
            Err(TokenError::InvalidDimension("stiffness"))
        );
        assert_eq!(
            SpringSpec {
                stiffness: 500.0,
                damping_ratio: 0.0,
                allow_overshoot: true,
            }
            .validate(),
            Err(TokenError::InvalidDimension("damping_ratio"))
        );
        assert_eq!(
            SpringSpec {
                stiffness: 500.0,
                damping_ratio: 0.8,
                allow_overshoot: false,
            }
            .validate(),
            Err(TokenError::InvalidDimension("allow_overshoot"))
        );
        Ok(())
    }

    #[test]
    fn validates_aspect_ratio_invariants() {
        assert_eq!(
            AspectRatioSpec {
                width: 0,
                height: 9,
            }
            .validate(),
            Err(TokenError::InvalidDimension("aspect_ratio"))
        );
        assert_eq!(
            AspectRatioSpec {
                width: 16,
                height: 0,
            }
            .validate(),
            Err(TokenError::InvalidDimension("aspect_ratio"))
        );

        let valid = AspectRatioSpec {
            width: 16,
            height: 9,
        };
        let bad_tokens = AspectRatioTokens {
            ultrawide_21_9: AspectRatioSpec {
                width: 0,
                height: 9,
            },
            widescreen_16_9: valid,
            classic_4_3: valid,
            square_1_1: valid,
            vertical_9_16: valid,
        };
        assert_eq!(
            bad_tokens.validate(),
            Err(TokenError::InvalidDimension("aspect_ratio"))
        );
    }
}
