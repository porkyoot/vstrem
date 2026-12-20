//! Pure Studio window configuration and CLI `--lang` locale parser.

use vstrem_i18n::UiLocale;

/// Configuration for the full 14-screen M3E Studio window (`--preview-window` / `--studio`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StudioConfig {
    /// Window / composite canvas width in pixels.
    pub width: u32,
    /// Window / composite canvas height in pixels.
    pub height: u32,
    /// Initial Plane 1 (`Fond`) Fluent UI locale (`--lang fr|en`).
    pub locale: UiLocale,
}

impl Default for StudioConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            locale: UiLocale::FrFr,
        }
    }
}

/// Parses a CLI `--lang` argument (`fr`, `fr-FR`, `en`, `en-US`) into [`UiLocale`].
///
/// # Errors
///
/// Returns an error string when `raw` does not match a supported locale code.
pub fn parse_cli_ui_locale(raw: &str) -> Result<UiLocale, String> {
    match raw {
        "fr" | "fr-FR" | "fr_FR" => Ok(UiLocale::FrFr),
        "en" | "en-US" | "en_US" => Ok(UiLocale::EnUs),
        _ => Err(format!(
            "unsupported UI locale `{raw}` (expected `fr` or `en`)"
        )),
    }
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::UiLocale;

    use super::{StudioConfig, parse_cli_ui_locale};

    #[test]
    fn default_config_uses_fr_and_parser_validates_codes() {
        assert_eq!(StudioConfig::default().locale, UiLocale::FrFr);
        assert_eq!(parse_cli_ui_locale("en"), Ok(UiLocale::EnUs));
        assert!(parse_cli_ui_locale("es").is_err());
    }
}
