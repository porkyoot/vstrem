//! Deterministic log-level filter specification and `EnvFilter` compilation.

use super::error::TelemetryError;
use std::collections::BTreeMap;
use tracing_subscriber::EnvFilter;

/// Structured verbosity level supported by `vstrem-telemetry`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    /// Fine-grained diagnostic tracing.
    Trace,
    /// Developer debugging information.
    Debug,
    /// Operational lifecycle information.
    Info,
    /// Recoverable anomaly or degraded condition.
    Warn,
    /// Unrecoverable or critical failure.
    Error,
}

impl LogLevel {
    /// Returns the lowercase `tracing` directive keyword for this level.
    #[must_use]
    pub const fn as_directive(self) -> &'static str {
        match self {
            Self::Trace => "trace",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }

    /// Converts this level into `tui_logger::LevelFilter`.
    #[must_use]
    pub const fn to_tui_level_filter(self) -> tui_logger::LevelFilter {
        match self {
            Self::Trace => tui_logger::LevelFilter::Trace,
            Self::Debug => tui_logger::LevelFilter::Debug,
            Self::Info => tui_logger::LevelFilter::Info,
            Self::Warn => tui_logger::LevelFilter::Warn,
            Self::Error => tui_logger::LevelFilter::Error,
        }
    }
}

/// Validated per-target (crate or module) verbosity override.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetDirective {
    target: String,
    level: LogLevel,
}

impl TargetDirective {
    /// Creates a validated per-target directive.
    ///
    /// # Errors
    ///
    /// Returns [`TelemetryError::InvalidTarget`] if `target` is empty or contains
    /// characters outside ASCII alphanumerics, `_`, `-`, or `:`.
    pub fn new(target: impl Into<String>, level: LogLevel) -> Result<Self, TelemetryError> {
        let target = target.into();
        let valid = !target.is_empty()
            && target
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b':'));
        if !valid {
            return Err(TelemetryError::InvalidTarget(target));
        }
        Ok(Self { target, level })
    }

    /// Returns the validated target name.
    #[must_use]
    pub fn target(&self) -> &str {
        &self.target
    }

    /// Returns the verbosity level assigned to this target.
    #[must_use]
    pub const fn level(&self) -> LogLevel {
        self.level
    }
}

/// Deterministic specification of default and per-target tracing levels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterSpec {
    default_level: LogLevel,
    targets: BTreeMap<String, LogLevel>,
}

impl FilterSpec {
    /// Creates a filter specification with the given default verbosity level.
    #[must_use]
    pub const fn new(default_level: LogLevel) -> Self {
        Self {
            default_level,
            targets: BTreeMap::new(),
        }
    }

    /// Returns a new specification with the given per-target directive applied.
    #[must_use]
    pub fn with_target(mut self, directive: TargetDirective) -> Self {
        self.targets.insert(directive.target, directive.level);
        self
    }

    /// Updates the default verbosity level in place.
    pub const fn set_default_level(&mut self, level: LogLevel) {
        self.default_level = level;
    }

    /// Inserts or updates a validated per-target verbosity level in place.
    pub fn set_target_level(&mut self, directive: TargetDirective) {
        self.targets.insert(directive.target, directive.level);
    }

    /// Returns the default verbosity level.
    #[must_use]
    pub const fn default_level(&self) -> LogLevel {
        self.default_level
    }

    /// Returns an iterator over `(target, level)` overrides in deterministic order.
    pub fn targets(&self) -> impl Iterator<Item = (&str, LogLevel)> {
        self.targets.iter().map(|(k, v)| (k.as_str(), *v))
    }

    /// Renders a deterministic `EnvFilter` directive string.
    #[must_use]
    pub fn to_directive_string(&self) -> String {
        let mut out = String::from(self.default_level.as_directive());
        for (target, level) in &self.targets {
            out.push(',');
            out.push_str(target);
            out.push('=');
            out.push_str(level.as_directive());
        }
        out
    }

    /// Compiles this specification into a `tracing_subscriber::EnvFilter`.
    ///
    /// # Errors
    ///
    /// Returns [`TelemetryError::InvalidFilterDirective`] if `EnvFilter` rejects the directive.
    pub fn build_env_filter(&self) -> Result<EnvFilter, TelemetryError> {
        let directive = self.to_directive_string();
        EnvFilter::try_new(&directive).map_err(|err| TelemetryError::InvalidFilterDirective {
            directive,
            reason: err.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{FilterSpec, LogLevel, TargetDirective, TelemetryError};

    #[test]
    fn builds_ordered_directive_and_maps_tui_levels() -> Result<(), TelemetryError> {
        let mut spec = FilterSpec::new(LogLevel::Warn);
        spec.set_target_level(TargetDirective::new("z_crate", LogLevel::Error)?);
        spec.set_target_level(TargetDirective::new("a_crate::mod", LogLevel::Debug)?);
        assert_eq!(
            spec.to_directive_string(),
            "warn,a_crate::mod=debug,z_crate=error"
        );
        assert_eq!(
            LogLevel::Trace.to_tui_level_filter(),
            tui_logger::LevelFilter::Trace
        );
        assert_eq!(
            LogLevel::Error.to_tui_level_filter(),
            tui_logger::LevelFilter::Error
        );
        let _filter = spec.build_env_filter()?;
        Ok(())
    }
}
