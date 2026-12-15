//! Semantic M3E and TUI log palette struct expressed in CIELAB `L*a*b*`.

use serde::{Deserialize, Serialize};

use super::lab::LabColor;
use super::telemetry_tokens::TelemetryTokens;

/// Complete semantic M3E and TUI log palette expressed strictly in CIELAB `L*a*b*`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThemePalette {
    /// Primary stage and card well surface.
    pub surface: LabColor,
    /// Primary high-contrast foreground text on `surface`.
    pub on_surface: LabColor,
    /// Secondary muted text on `surface` and `surface_container`.
    pub on_surface_variant: LabColor,
    /// Lowest recessed container tier.
    pub surface_container_low: LabColor,
    /// Elevated container tier (Navigation Rail, Inspector Drawer, glassmorphic dock).
    pub surface_container: LabColor,
    /// Highest interactive container tier.
    pub surface_container_high: LabColor,
    /// Primary UI border and focus outline color.
    pub outline: LabColor,
    /// Subtle hairline divider color.
    pub outline_variant: LabColor,
    /// Primary accent (Solarized cyan).
    pub primary: LabColor,
    /// Foreground text on `primary`.
    pub on_primary: LabColor,
    /// Tonal container for primary controls.
    pub primary_container: LabColor,
    /// Foreground text on `primary_container`.
    pub on_primary_container: LabColor,
    /// Secondary accent (Solarized blue).
    pub secondary: LabColor,
    /// Foreground text on `secondary`.
    pub on_secondary: LabColor,
    /// Warning semantic role (Solarized amber/yellow).
    pub warning: LabColor,
    /// Foreground text on `warning`.
    pub on_warning: LabColor,
    /// Success semantic role (Solarized green).
    pub success: LabColor,
    /// Foreground text on `success`.
    pub on_success: LabColor,
    /// Error semantic role (Solarized red).
    pub error: LabColor,
    /// Foreground text on `error`.
    pub on_error: LabColor,
    /// TUI `TRACE` severity color.
    pub log_trace: LabColor,
    /// TUI `DEBUG` severity color.
    pub log_debug: LabColor,
    /// TUI `INFO` severity color.
    pub log_info: LabColor,
    /// TUI `WARN` severity color.
    pub log_warn: LabColor,
    /// TUI `ERROR` severity color.
    pub log_error: LabColor,
}

impl ThemePalette {
    /// Projects this full theme palette into the compact [`TelemetryTokens`] view.
    #[must_use]
    pub const fn to_telemetry_tokens(self) -> TelemetryTokens {
        TelemetryTokens {
            background: self.surface,
            surface: self.surface_container,
            foreground: self.on_surface,
            muted: self.on_surface_variant,
            border: self.outline,
            trace: self.log_trace,
            debug: self.log_debug,
            info: self.log_info,
            warn: self.log_warn,
            error: self.log_error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ThemePalette;
    use crate::error::TokenError;
    use crate::lab::LabColor;

    #[test]
    fn projects_all_telemetry_channels() -> Result<(), TokenError> {
        let c = LabColor::new(50.0, 0.0, 0.0)?;
        let err = LabColor::new(47.0, 64.0, 43.0)?;
        let p = ThemePalette {
            surface: c,
            on_surface: c,
            on_surface_variant: c,
            surface_container_low: c,
            surface_container: c,
            surface_container_high: c,
            outline: c,
            outline_variant: c,
            primary: c,
            on_primary: c,
            primary_container: c,
            on_primary_container: c,
            secondary: c,
            on_secondary: c,
            warning: c,
            on_warning: c,
            success: c,
            on_success: c,
            error: err,
            on_error: c,
            log_trace: c,
            log_debug: c,
            log_info: c,
            log_warn: c,
            log_error: err,
        };
        let t = p.to_telemetry_tokens();
        assert_eq!(t.background, c);
        assert_eq!(t.error, err);
        Ok(())
    }
}
