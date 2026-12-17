//! Solarized Dark & Light CIELAB palette loader for `tokens/palette.cielab.toml`.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::error::TokenError;
use super::telemetry_tokens::TelemetryTokens;
use super::theme_palette::ThemePalette;
use super::wcag::validate_theme_wcag;

static EMBEDDED_PALETTE: OnceLock<Option<PaletteTokens>> = OnceLock::new();

fn embedded_palette() -> Option<&'static PaletteTokens> {
    EMBEDDED_PALETTE
        .get_or_init(|| PaletteTokens::embedded().ok())
        .as_ref()
}

const EMBEDDED_PALETTE_TOML: &str = include_str!("../../../tokens/palette.cielab.toml");

/// Root palette Single Source of Truth containing Solarized Dark and Light themes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PaletteTokens {
    /// Solarized Dark CIELAB theme.
    pub solarized_dark: ThemePalette,
    /// Solarized Light CIELAB theme.
    pub solarized_light: ThemePalette,
}

impl PaletteTokens {
    /// Parses and validates a CIELAB palette TOML document against WCAG 2.2 AA.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError::InvalidToml`] if deserialization or CIELAB channel validation
    /// fails, or [`TokenError::InsufficientContrast`] if either theme fails WCAG 2.2 AA.
    pub fn from_toml(source: &str) -> Result<Self, TokenError> {
        let tokens: Self =
            toml::from_str(source).map_err(|err| TokenError::InvalidToml(err.to_string()))?;
        validate_theme_wcag(&tokens.solarized_dark)?;
        validate_theme_wcag(&tokens.solarized_light)?;
        Ok(tokens)
    }

    /// Loads and validates the embedded `tokens/palette.cielab.toml` Single Source of Truth.
    ///
    /// # Errors
    ///
    /// Returns [`TokenError`] if the embedded TOML fails parsing or WCAG 2.2 validation.
    pub fn embedded() -> Result<Self, TokenError> {
        Self::from_toml(EMBEDDED_PALETTE_TOML)
    }
}

impl TelemetryTokens {
    /// Canonical Solarized Dark telemetry palette derived from `tokens/palette.cielab.toml`.
    #[must_use]
    pub fn solarized_dark() -> Self {
        embedded_palette().map_or_else(Self::zeroed, |p| p.solarized_dark.to_telemetry_tokens())
    }

    /// Canonical Solarized Light telemetry palette derived from `tokens/palette.cielab.toml`.
    #[must_use]
    pub fn solarized_light() -> Self {
        embedded_palette().map_or_else(Self::zeroed, |p| p.solarized_light.to_telemetry_tokens())
    }
}

#[cfg(test)]
mod tests {
    use super::PaletteTokens;
    use crate::error::TokenError;

    #[test]
    fn palette_from_toml_rejects_malformed_and_loads_embedded() -> Result<(), TokenError> {
        assert!(matches!(
            PaletteTokens::from_toml("not valid toml = ["),
            Err(TokenError::InvalidToml(_))
        ));

        let palettes = PaletteTokens::embedded()?;
        let telemetry = palettes.solarized_dark.to_telemetry_tokens();
        assert_eq!(telemetry.background, palettes.solarized_dark.surface);
        assert_eq!(telemetry.surface, palettes.solarized_dark.surface_container);
        assert_eq!(telemetry.foreground, palettes.solarized_dark.on_surface);
        assert_eq!(telemetry.trace, palettes.solarized_dark.log_trace);
        assert_eq!(telemetry.error, palettes.solarized_dark.log_error);
        assert_eq!(
            super::TelemetryTokens::solarized_dark(),
            palettes.solarized_dark.to_telemetry_tokens()
        );
        assert_eq!(
            super::TelemetryTokens::solarized_light(),
            palettes.solarized_light.to_telemetry_tokens()
        );
        Ok(())
    }
}
