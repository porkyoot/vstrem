//! Typed errors for `vstrem-telemetry` filter parsing, reloading, and subscriber setup.

use thiserror::Error;

/// Errors returned by the `vstrem-telemetry` instrumentation pipeline.
#[derive(Debug, Error)]
pub enum TelemetryError {
    /// Target crate/module name is empty or contains invalid characters.
    #[error("invalid tracing target directive: `{0}`")]
    InvalidTarget(String),

    /// Failed to parse an `EnvFilter` directive string.
    #[error("failed to parse tracing filter directive `{directive}`: {reason}")]
    InvalidFilterDirective {
        /// Directive string that failed to parse.
        directive: String,
        /// Underlying parser error message.
        reason: String,
    },

    /// Failed to reload the active `EnvFilter` handle.
    #[error("failed to reload tracing filter: {0}")]
    ReloadFailed(String),

    /// A global tracing subscriber was already installed in this process.
    #[error("global tracing subscriber already initialized: {0}")]
    GlobalInitFailed(String),

    /// Internal state lock was poisoned.
    #[error("telemetry filter state lock poisoned")]
    StateLockPoisoned,
}
