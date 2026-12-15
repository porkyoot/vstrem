//! Structured `tracing` instrumentation and `ratatui`/`tui-logger` telemetry bridge for `vstrem`.

mod config;
mod error;
mod filter;
mod palette;
mod pipeline;
mod widget;

pub use config::{OutputMode, TelemetryConfig};
pub use error::TelemetryError;
pub use filter::{FilterSpec, LogLevel, TargetDirective};
pub use palette::{TelemetryPalette, lab_to_ansi};
pub use pipeline::{TelemetryReloadHandle, build_subscriber, init_global_telemetry};
pub use widget::configure_tui_logger_widget;
