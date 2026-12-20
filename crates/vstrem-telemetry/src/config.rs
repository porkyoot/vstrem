//! Configuration types for the `vstrem-telemetry` subscriber pipeline.

use super::filter::{FilterSpec, LogLevel, TargetDirective};

/// Output sink configuration for the telemetry pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// Emit structured ANSI logs to stderr (and the in-memory [`crate::DaemonLogRing`]).
    ConsoleOnly,
    /// Route events exclusively to the in-memory [`crate::DaemonLogRing`] (quiet stderr for TUI).
    TuiOnly,
    /// Emit structured ANSI logs to stderr while feeding [`crate::DaemonLogRing`].
    ConsoleAndTui,
}

/// Configuration for building a modular `tracing` subscriber pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryConfig {
    filter: FilterSpec,
    output_mode: OutputMode,
    ansi_console: bool,
}

impl TelemetryConfig {
    /// Creates a new telemetry configuration with ANSI console output enabled by default.
    #[must_use]
    pub const fn new(default_level: LogLevel, output_mode: OutputMode) -> Self {
        Self {
            filter: FilterSpec::new(default_level),
            output_mode,
            ansi_console: true,
        }
    }

    /// Attaches a validated per-target verbosity override.
    #[must_use]
    pub fn with_target(mut self, directive: TargetDirective) -> Self {
        self.filter = self.filter.with_target(directive);
        self
    }

    /// Enables or disables ANSI escape sequences on the console formatter.
    #[must_use]
    pub const fn with_ansi_console(mut self, enabled: bool) -> Self {
        self.ansi_console = enabled;
        self
    }

    /// Returns the initial filter specification.
    #[must_use]
    pub const fn filter(&self) -> &FilterSpec {
        &self.filter
    }

    /// Returns the configured output routing mode.
    #[must_use]
    pub const fn output_mode(&self) -> OutputMode {
        self.output_mode
    }

    /// Returns whether ANSI escape sequences are enabled on the console writer.
    #[must_use]
    pub const fn ansi_console(&self) -> bool {
        self.ansi_console
    }
}

#[cfg(test)]
mod tests {
    use super::super::error::TelemetryError;
    use super::{LogLevel, OutputMode, TargetDirective, TelemetryConfig};

    #[test]
    fn builder_configures_mode_ansi_and_targets() -> Result<(), TelemetryError> {
        let config = TelemetryConfig::new(LogLevel::Info, OutputMode::ConsoleAndTui)
            .with_ansi_console(false)
            .with_target(TargetDirective::new("vstrem_core", LogLevel::Debug)?);
        assert_eq!(config.output_mode(), OutputMode::ConsoleAndTui);
        assert!(!config.ansi_console());
        assert_eq!(
            config.filter().to_directive_string(),
            "info,vstrem_core=debug"
        );
        Ok(())
    }
}
