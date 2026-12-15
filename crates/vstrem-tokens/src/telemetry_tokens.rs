//! Semantic Solarized CIELAB `L*a*b*` token sets for telemetry and TUI rendering.

use super::lab::LabColor;

/// Semantic CIELAB `L*a*b*` color tokens consumed by `vstrem-telemetry`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TelemetryTokens {
    /// Primary canvas background (`base03` in dark, `base3` in light).
    pub background: LabColor,
    /// Elevated panel surface (`base02` in dark, `base2` in light).
    pub surface: LabColor,
    /// Primary body text (`base0` in dark, `base00` in light).
    pub foreground: LabColor,
    /// Secondary / muted metadata (`base01` in dark, `base1` in light).
    pub muted: LabColor,
    /// Border / divider chrome (`base01` in dark, `base1` in light).
    pub border: LabColor,
    /// `TRACE` severity color (Solarized violet).
    pub trace: LabColor,
    /// `DEBUG` severity color (Solarized cyan).
    pub debug: LabColor,
    /// `INFO` severity color (Solarized green).
    pub info: LabColor,
    /// `WARN` severity color (Solarized yellow).
    pub warn: LabColor,
    /// `ERROR` severity color (Solarized red).
    pub error: LabColor,
}

impl TelemetryTokens {
    /// Canonical Solarized Dark telemetry palette expressed in CIELAB `L*a*b*`.
    #[must_use]
    pub const fn solarized_dark() -> Self {
        Self {
            background: LabColor::from_canonical(15.0, -12.0, -12.0),
            surface: LabColor::from_canonical(20.0, -12.0, -12.0),
            foreground: LabColor::from_canonical(60.0, -6.0, -3.0),
            muted: LabColor::from_canonical(45.0, -7.0, -7.0),
            border: LabColor::from_canonical(45.0, -7.0, -7.0),
            trace: LabColor::from_canonical(50.0, 15.0, -45.0),
            debug: LabColor::from_canonical(60.0, -35.0, -5.0),
            info: LabColor::from_canonical(60.0, -20.0, 65.0),
            warn: LabColor::from_canonical(60.0, 10.0, 65.0),
            error: LabColor::from_canonical(50.0, 65.0, 45.0),
        }
    }

    /// Canonical Solarized Light telemetry palette expressed in CIELAB `L*a*b*`.
    #[must_use]
    pub const fn solarized_light() -> Self {
        Self {
            background: LabColor::from_canonical(97.0, 0.0, 10.0),
            surface: LabColor::from_canonical(92.0, 0.0, 10.0),
            foreground: LabColor::from_canonical(50.0, -7.0, -7.0),
            muted: LabColor::from_canonical(65.0, -5.0, -2.0),
            border: LabColor::from_canonical(65.0, -5.0, -2.0),
            trace: LabColor::from_canonical(50.0, 15.0, -45.0),
            debug: LabColor::from_canonical(60.0, -35.0, -5.0),
            info: LabColor::from_canonical(60.0, -20.0, 65.0),
            warn: LabColor::from_canonical(60.0, 10.0, 65.0),
            error: LabColor::from_canonical(50.0, 65.0, 45.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LabColor, TelemetryTokens};

    fn assert_lab(actual: LabColor, l: f32, a: f32, b: f32) {
        assert!((actual.l() - l).abs() < f32::EPSILON);
        assert!((actual.a() - a).abs() < f32::EPSILON);
        assert!((actual.b() - b).abs() < f32::EPSILON);
    }

    #[test]
    fn dark_preset_matches_canonical_solarized_cielab() {
        let dark = TelemetryTokens::solarized_dark();
        assert_lab(dark.background, 15.0, -12.0, -12.0);
        assert_lab(dark.surface, 20.0, -12.0, -12.0);
        assert_lab(dark.foreground, 60.0, -6.0, -3.0);
        assert_lab(dark.muted, 45.0, -7.0, -7.0);
        assert_lab(dark.border, 45.0, -7.0, -7.0);
        assert_lab(dark.trace, 50.0, 15.0, -45.0);
        assert_lab(dark.debug, 60.0, -35.0, -5.0);
        assert_lab(dark.info, 60.0, -20.0, 65.0);
        assert_lab(dark.warn, 60.0, 10.0, 65.0);
        assert_lab(dark.error, 50.0, 65.0, 45.0);
    }

    #[test]
    fn light_preset_matches_canonical_solarized_cielab() {
        let light = TelemetryTokens::solarized_light();
        assert_lab(light.background, 97.0, 0.0, 10.0);
        assert_lab(light.surface, 92.0, 0.0, 10.0);
        assert_lab(light.foreground, 50.0, -7.0, -7.0);
        assert_lab(light.muted, 65.0, -5.0, -2.0);
        assert_lab(light.border, 65.0, -5.0, -2.0);
        assert_lab(light.trace, 50.0, 15.0, -45.0);
        assert_lab(light.debug, 60.0, -35.0, -5.0);
        assert_lab(light.info, 60.0, -20.0, 65.0);
        assert_lab(light.warn, 60.0, 10.0, 65.0);
        assert_lab(light.error, 50.0, 65.0, 45.0);
    }
}
