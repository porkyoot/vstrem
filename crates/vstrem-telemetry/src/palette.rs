//! Token-derived telemetry palette with zero hardcoded ANSI or TUI colors.

use crossterm::style::Color as AnsiColor;
use ratatui::style::{Color as TuiColor, Style};
use vstrem_tokens::{LabColor, TelemetryTokens};

/// Resolved TUI and ANSI color palette derived strictly from `vstrem-tokens`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TelemetryPalette {
    background: TuiColor,
    surface: TuiColor,
    foreground: TuiColor,
    muted: TuiColor,
    border: TuiColor,
    trace: TuiColor,
    debug: TuiColor,
    info: TuiColor,
    warn: TuiColor,
    error: TuiColor,
}

impl TelemetryPalette {
    /// Builds a [`TelemetryPalette`] from canonical CIELAB `L*a*b*` [`TelemetryTokens`].
    #[must_use]
    pub fn from_tokens(tokens: &TelemetryTokens) -> Self {
        Self {
            background: lab_to_tui(tokens.background),
            surface: lab_to_tui(tokens.surface),
            foreground: lab_to_tui(tokens.foreground),
            muted: lab_to_tui(tokens.muted),
            border: lab_to_tui(tokens.border),
            trace: lab_to_tui(tokens.trace),
            debug: lab_to_tui(tokens.debug),
            info: lab_to_tui(tokens.info),
            warn: lab_to_tui(tokens.warn),
            error: lab_to_tui(tokens.error),
        }
    }

    /// Base canvas style (foreground over background).
    #[must_use]
    pub fn base_style(&self) -> Style {
        Style::default().fg(self.foreground).bg(self.background)
    }

    /// Elevated panel surface style.
    #[must_use]
    pub fn surface_style(&self) -> Style {
        Style::default().fg(self.foreground).bg(self.surface)
    }

    /// Border and chrome style.
    #[must_use]
    pub fn border_style(&self) -> Style {
        Style::default().fg(self.border).bg(self.background)
    }

    /// Muted metadata style.
    #[must_use]
    pub fn muted_style(&self) -> Style {
        Style::default().fg(self.muted)
    }

    /// Style for `TRACE` log entries.
    #[must_use]
    pub fn trace_style(&self) -> Style {
        Style::default().fg(self.trace)
    }

    /// Style for `DEBUG` log entries.
    #[must_use]
    pub fn debug_style(&self) -> Style {
        Style::default().fg(self.debug)
    }

    /// Style for `INFO` log entries.
    #[must_use]
    pub fn info_style(&self) -> Style {
        Style::default().fg(self.info)
    }

    /// Style for `WARN` log entries.
    #[must_use]
    pub fn warn_style(&self) -> Style {
        Style::default().fg(self.warn)
    }

    /// Style for `ERROR` log entries.
    #[must_use]
    pub fn error_style(&self) -> Style {
        Style::default().fg(self.error)
    }
}

/// Converts a CIELAB token to a `crossterm` RGB ANSI color for console formatters.
#[must_use]
pub fn lab_to_ansi(color: LabColor) -> AnsiColor {
    let rgb = color.to_srgb8();
    AnsiColor::Rgb {
        r: rgb.r,
        g: rgb.g,
        b: rgb.b,
    }
}

/// Converts a CIELAB token to a `ratatui` RGB color for TUI widgets.
#[must_use]
pub fn lab_to_tui(color: LabColor) -> TuiColor {
    let rgb = color.to_srgb8();
    TuiColor::Rgb(rgb.r, rgb.g, rgb.b)
}

#[cfg(test)]
mod tests {
    use super::{TelemetryPalette, lab_to_ansi};
    use crossterm::style::Color as AnsiColor;
    use ratatui::style::Color as TuiColor;
    use vstrem_tokens::TelemetryTokens;

    #[test]
    fn converts_solarized_tokens_to_tui_and_ansi_rgb() {
        let tokens = TelemetryTokens::solarized_light();
        let palette = TelemetryPalette::from_tokens(&tokens);
        let bg = tokens.background.to_srgb8();
        assert_eq!(
            palette.base_style().bg,
            Some(TuiColor::Rgb(bg.r, bg.g, bg.b))
        );
        assert_eq!(
            lab_to_ansi(tokens.background),
            AnsiColor::Rgb {
                r: bg.r,
                g: bg.g,
                b: bg.b,
            }
        );
        assert_ne!(palette.surface_style().bg, palette.base_style().bg);
        assert_ne!(palette.border_style().fg, palette.error_style().fg);
        assert_ne!(palette.muted_style().fg, palette.info_style().fg);
    }
}
