//! Typed error definitions for `vstrem-tokens`.

use core::fmt;

/// Error returned when constructing or validating visual tokens.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenError {
    /// One or more CIELAB channels are `NaN` or infinite.
    NonFiniteChannel,
    /// CIELAB lightness `L*` is outside the canonical `[0.0, 100.0]` range.
    LightnessOutOfRange(f32),
    /// A foreground/background pair violates WCAG 2.2 contrast requirements.
    InsufficientContrast {
        /// Semantic name of the failing foreground/background pair.
        pair: &'static str,
        /// Computed WCAG 2.2 contrast ratio.
        ratio: f32,
        /// Minimum required WCAG 2.2 contrast ratio.
        minimum: f32,
    },
    /// TOML token source failed to parse or deserialize.
    InvalidToml(String),
    /// A dimensional, spring, or aspect-ratio token violates its mathematical domain.
    InvalidDimension(&'static str),
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteChannel => f.write_str("CIELAB channel must be finite"),
            Self::LightnessOutOfRange(l) => {
                write!(f, "CIELAB lightness L*={l} is outside [0.0, 100.0]")
            }
            Self::InsufficientContrast {
                pair,
                ratio,
                minimum,
            } => write!(
                f,
                "WCAG contrast for {pair} is {ratio:.2}:1 (minimum {minimum:.1}:1)"
            ),
            Self::InvalidToml(msg) => write!(f, "invalid token TOML: {msg}"),
            Self::InvalidDimension(field) => write!(f, "invalid dimension token: {field}"),
        }
    }
}

impl std::error::Error for TokenError {}

#[cfg(test)]
mod tests {
    use super::TokenError;

    #[test]
    fn display_formats_all_token_error_variants() {
        assert_ne!(TokenError::NonFiniteChannel.to_string(), "");
        assert!(
            TokenError::LightnessOutOfRange(120.0)
                .to_string()
                .contains("120")
        );
        assert!(
            TokenError::InsufficientContrast {
                pair: "text",
                ratio: 2.0,
                minimum: 4.5,
            }
            .to_string()
            .contains("text")
        );
        assert!(
            TokenError::InvalidToml("eof".to_owned())
                .to_string()
                .contains("eof")
        );
        assert!(
            TokenError::InvalidDimension("gap")
                .to_string()
                .contains("gap")
        );
    }
}
