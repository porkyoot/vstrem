//! Modular `tracing-subscriber` pipeline with hot `ReloadHandle` and `DaemonLogRing` routing.

use std::sync::{Arc, Mutex};

use tracing::Dispatch;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{EnvFilter, Registry, fmt, reload};

use super::config::{OutputMode, TelemetryConfig};
use super::error::TelemetryError;
use super::filter::{FilterSpec, LogLevel, TargetDirective};
use super::log_layer::DaemonLogLayer;
use super::log_ring::DaemonLogRing;

type ReloadFn = dyn Fn(EnvFilter) -> Result<(), TelemetryError> + Send + Sync;

/// Thread-safe handle allowing hot runtime updates of `tracing` verbosity levels.
#[derive(Clone)]
pub struct TelemetryReloadHandle {
    spec: Arc<Mutex<FilterSpec>>,
    reload_fn: Arc<ReloadFn>,
    log_ring: DaemonLogRing,
}

impl TelemetryReloadHandle {
    /// Returns the shared [`DaemonLogRing`] fed by the active `tracing` subscriber.
    #[must_use]
    pub const fn log_ring(&self) -> &DaemonLogRing {
        &self.log_ring
    }

    /// Updates the default verbosity level at runtime.
    ///
    /// # Errors
    ///
    /// Returns [`TelemetryError::StateLockPoisoned`] or [`TelemetryError::ReloadFailed`]
    /// if the underlying reload handle cannot be updated.
    pub fn set_default_level(&self, level: LogLevel) -> Result<(), TelemetryError> {
        self.update_spec(|spec| spec.set_default_level(level))
    }

    /// Updates or inserts a per-target verbosity level at runtime.
    ///
    /// # Errors
    ///
    /// Returns [`TelemetryError::InvalidTarget`], [`TelemetryError::StateLockPoisoned`],
    /// or [`TelemetryError::ReloadFailed`] on failure.
    pub fn set_target_level(
        &self,
        target: impl Into<String>,
        level: LogLevel,
    ) -> Result<(), TelemetryError> {
        let directive = TargetDirective::new(target, level)?;
        self.update_spec(|spec| spec.set_target_level(directive))
    }

    /// Replaces the complete filter specification at runtime.
    ///
    /// # Errors
    ///
    /// Returns [`TelemetryError::StateLockPoisoned`] or [`TelemetryError::ReloadFailed`]
    /// on failure.
    pub fn replace_filter(&self, next: FilterSpec) -> Result<(), TelemetryError> {
        self.update_spec(|spec| *spec = next)
    }

    /// Returns a snapshot of the active [`FilterSpec`].
    ///
    /// # Errors
    ///
    /// Returns [`TelemetryError::StateLockPoisoned`] if the filter mutex is poisoned.
    pub fn current_spec(&self) -> Result<FilterSpec, TelemetryError> {
        self.spec
            .lock()
            .map(|guard| guard.clone())
            .map_err(|_| TelemetryError::StateLockPoisoned)
    }

    fn update_spec(&self, mutate: impl FnOnce(&mut FilterSpec)) -> Result<(), TelemetryError> {
        let snapshot = {
            let mut guard = self
                .spec
                .lock()
                .map_err(|_| TelemetryError::StateLockPoisoned)?;
            mutate(&mut guard);
            guard.clone()
        };
        let env_filter = snapshot.build_env_filter()?;
        (self.reload_fn)(env_filter)
    }
}

/// Builds a modular `tracing::Dispatch` and its hot [`TelemetryReloadHandle`].
///
/// # Errors
///
/// Returns [`TelemetryError::InvalidFilterDirective`] if the initial filter cannot be parsed.
pub fn build_subscriber(
    config: &TelemetryConfig,
) -> Result<(Dispatch, TelemetryReloadHandle), TelemetryError> {
    let env_filter = config.filter().build_env_filter()?;
    let (filter_layer, reload_handle) = reload::Layer::new(env_filter);

    let reload_fn: Arc<ReloadFn> = Arc::new(move |next_filter| {
        reload_handle
            .reload(next_filter)
            .map_err(|err| TelemetryError::ReloadFailed(err.to_string()))
    });

    let log_ring = DaemonLogRing::default();
    let dispatch = build_dispatch(config, filter_layer, log_ring.clone());

    let handle = TelemetryReloadHandle {
        spec: Arc::new(Mutex::new(config.filter().clone())),
        reload_fn,
        log_ring,
    };

    Ok((dispatch, handle))
}

fn build_dispatch(
    config: &TelemetryConfig,
    filter_layer: reload::Layer<EnvFilter, Registry>,
    log_ring: DaemonLogRing,
) -> Dispatch {
    let ring_layer = DaemonLogLayer::new(log_ring);
    match config.output_mode() {
        OutputMode::ConsoleOnly | OutputMode::ConsoleAndTui => {
            let fmt_layer = fmt::layer()
                .with_ansi(config.ansi_console())
                .with_target(true)
                .with_writer(std::io::stderr);
            Dispatch::new(
                Registry::default()
                    .with(filter_layer)
                    .with(ring_layer)
                    .with(fmt_layer),
            )
        }
        OutputMode::TuiOnly => {
            Dispatch::new(Registry::default().with(filter_layer).with(ring_layer))
        }
    }
}

/// Installs the modular telemetry pipeline as the global `tracing` subscriber.
///
/// # Errors
///
/// Returns [`TelemetryError::InvalidFilterDirective`] if the filter is invalid, or
/// [`TelemetryError::GlobalInitFailed`] if a global subscriber is already registered.
pub fn init_global_telemetry(
    config: &TelemetryConfig,
) -> Result<TelemetryReloadHandle, TelemetryError> {
    let (dispatch, handle) = build_subscriber(config)?;
    tracing::dispatcher::set_global_default(dispatch)
        .map_err(|err| TelemetryError::GlobalInitFailed(err.to_string()))?;
    Ok(handle)
}

#[cfg(test)]
mod tests {
    use super::{
        FilterSpec, LogLevel, OutputMode, TargetDirective, TelemetryConfig, TelemetryError,
        build_subscriber,
    };

    #[test]
    fn builds_tui_only_pipeline_and_tracks_spec_snapshot() -> Result<(), TelemetryError> {
        let config = TelemetryConfig::new(LogLevel::Info, OutputMode::TuiOnly)
            .with_ansi_console(false)
            .with_target(TargetDirective::new("vstrem_core", LogLevel::Debug)?);
        let (dispatch, handle) = build_subscriber(&config)?;

        assert_eq!(config.output_mode(), OutputMode::TuiOnly);
        assert_eq!(config.filter().default_level(), LogLevel::Info);

        tracing::dispatcher::with_default(&dispatch, || {
            assert!(tracing::enabled!(target: "vstrem_core", tracing::Level::DEBUG));
            tracing::info!(target: "vstrem_core", "ring_event_captured");
        });
        assert_eq!(handle.log_ring().since(0).0.len(), 1);

        handle.replace_filter(FilterSpec::new(LogLevel::Error))?;
        assert_eq!(handle.current_spec()?.default_level(), LogLevel::Error);
        Ok(())
    }
}
