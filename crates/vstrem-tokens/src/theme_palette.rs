//! Semantic M3E and TUI log palette struct expressed in CIELAB `L*a*b*`.

use serde::{Deserialize, Serialize};

use super::lab::LabColor;
use super::telemetry_tokens::TelemetryTokens;

/// Complete semantic M3E, 3D Gizmo, and TUI palette expressed strictly in CIELAB `L*a*b*`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThemePalette {
    /// Main 3D stage backdrop & Kitty TUI canvas (`Base03` dark / `Base3` light).
    pub surface: LabColor,
    /// Deep modal scrim surface step.
    pub surface_dim: LabColor,
    /// Transparency checkerboard tile A.
    pub surface_alpha_checker_a: LabColor,
    /// Transparency checkerboard tile B.
    pub surface_alpha_checker_b: LabColor,
    /// Lowest recessed container tier.
    pub surface_container_lowest: LabColor,
    /// Low recessed container tier.
    pub surface_container_low: LabColor,
    /// Level 1 panel container (`Base02` dark / `Base2` light — `NavRail`, Inspector, Cards).
    pub surface_container: LabColor,
    /// Level 2 nested tonal card & inactive thick slider track.
    pub surface_container_high: LabColor,
    /// Level 3 floating toolbar & hovered VR hit-target container.
    pub surface_container_highest: LabColor,
    /// High-contrast headings & active readouts (`Base2` dark / `Base02` light).
    pub on_surface: LabColor,
    /// Primary UI labels & TUI standard output (`Base1` dark / `Base01` light).
    pub on_surface_body: LabColor,
    /// Secondary captions & inactive icons (`Base0` dark / `Base00` light).
    pub on_surface_variant: LabColor,
    /// Focused input outlines & curve axes.
    pub outline: LabColor,
    /// Subtle 1px card borders & chip dividers.
    pub outline_variant: LabColor,
    /// Primary accent (Solarized Cyan — active controls, VR laser focus, main curves).
    pub primary: LabColor,
    /// Foreground text on `primary`.
    pub on_primary: LabColor,
    /// Tonal container for primary controls.
    pub primary_container: LabColor,
    /// Foreground text on `primary_container`.
    pub on_primary_container: LabColor,
    /// Secondary accent (Solarized Green — Virtual Camera ON, healthy telemetry, Apply to Live).
    pub secondary: LabColor,
    /// Foreground text on `secondary`.
    pub on_secondary: LabColor,
    /// Tonal container for secondary actions.
    pub secondary_container: LabColor,
    /// Foreground text on `secondary_container`.
    pub on_secondary_container: LabColor,
    /// Tertiary accent (Solarized Magenta — Staged Drafts, LIVE `PiP` badge, Ghost handles, mirror).
    pub tertiary: LabColor,
    /// Foreground text on `tertiary`.
    pub on_tertiary: LabColor,
    /// Tonal container for tertiary accents.
    pub tertiary_container: LabColor,
    /// Foreground text on `tertiary_container`.
    pub on_tertiary_container: LabColor,
    /// Warning semantic role (Solarized Yellow — WARN logs & light cone guides).
    pub warning: LabColor,
    /// Foreground text on `warning`.
    pub on_warning: LabColor,
    /// Over-budget frame time alert (Solarized Orange).
    pub orange_alert: LabColor,
    /// Error semantic role (Solarized Red — ERR logs & destructive resets).
    pub error: LabColor,
    /// Foreground text on `error`.
    pub on_error: LabColor,
    /// Auxiliary OSC/IPC channel tags (Solarized Violet).
    pub violet_aux: LabColor,
    /// 3D spatial X-axis gizmo color (Solarized Red).
    pub gizmo_x: LabColor,
    /// 3D spatial Y-axis gizmo color (Solarized Green).
    pub gizmo_y: LabColor,
    /// 3D spatial Z-axis gizmo color (Solarized Blue).
    pub gizmo_z: LabColor,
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

    fn uniform_palette(fill: LabColor, err: LabColor) -> ThemePalette {
        ThemePalette {
            surface: fill,
            surface_dim: fill,
            surface_alpha_checker_a: fill,
            surface_alpha_checker_b: fill,
            surface_container_lowest: fill,
            surface_container_low: fill,
            surface_container: fill,
            surface_container_high: fill,
            surface_container_highest: fill,
            on_surface: fill,
            on_surface_body: fill,
            on_surface_variant: fill,
            outline: fill,
            outline_variant: fill,
            primary: fill,
            on_primary: fill,
            primary_container: fill,
            on_primary_container: fill,
            secondary: fill,
            on_secondary: fill,
            secondary_container: fill,
            on_secondary_container: fill,
            tertiary: fill,
            on_tertiary: fill,
            tertiary_container: fill,
            on_tertiary_container: fill,
            warning: fill,
            on_warning: fill,
            orange_alert: fill,
            error: err,
            on_error: fill,
            violet_aux: fill,
            gizmo_x: err,
            gizmo_y: fill,
            gizmo_z: fill,
            log_trace: fill,
            log_debug: fill,
            log_info: fill,
            log_warn: fill,
            log_error: err,
        }
    }

    #[test]
    fn projects_all_telemetry_channels() -> Result<(), TokenError> {
        let c = LabColor::new(50.0, 0.0, 0.0)?;
        let err = LabColor::new(47.0, 64.0, 43.0)?;
        let p = uniform_palette(c, err);
        let t = p.to_telemetry_tokens();
        assert_eq!(t.background, c);
        assert_eq!(t.error, err);
        Ok(())
    }
}
