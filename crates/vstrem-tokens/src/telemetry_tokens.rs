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
    pub(crate) const fn zeroed() -> Self {
        let zero = LabColor::from_canonical(0.0, 0.0, 0.0);
        Self {
            background: zero,
            surface: zero,
            foreground: zero,
            muted: zero,
            border: zero,
            trace: zero,
            debug: zero,
            info: zero,
            warn: zero,
            error: zero,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TelemetryTokens;

    #[test]
    fn zeroed_initializes_all_channels_at_zero_luminance() {
        let z = TelemetryTokens::zeroed();
        assert!((z.background.l() - 0.0).abs() < f32::EPSILON);
        assert_eq!(z.background, z.error);
    }
}
