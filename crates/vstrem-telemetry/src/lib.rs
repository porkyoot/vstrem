//! Structured `tracing` instrumentation and `ratatui`/`tui-logger` telemetry bridge for `vstrem`.

mod config;
mod dashboard_state;
mod dashboard_view;
mod error;
mod filter;
mod kitty_tui;
mod log_layer;
mod log_ring;
mod metrics_ring;
mod palette;
mod pipeline;
mod remote_log_view;
mod scrub;
mod scrub_ansi;
mod snapshot;
mod widget;

pub use config::{OutputMode, TelemetryConfig};
pub use dashboard_state::{TuiDashboardState, TuiKeyAction};
pub use dashboard_view::render_dashboard;
pub use error::TelemetryError;
pub use filter::{FilterSpec, LogLevel, TargetDirective};
pub use kitty_tui::{format_frame_sparkline, matches_log_query, render_kitty_tui_header};
pub use log_layer::DaemonLogLayer;
pub use log_ring::{DEFAULT_LOG_RING_CAPACITY, DaemonLogEntry, DaemonLogRing};
pub use metrics_ring::FrameMetricsRing;
pub use palette::{TelemetryPalette, lab_to_ansi, lab_to_tui};
pub use pipeline::{TelemetryReloadHandle, build_subscriber, init_global_telemetry};
pub use remote_log_view::render_dashboard_with_logs;
pub use scrub::scrub_sensitive_log_text;
pub use snapshot::{SnapshotMetrics, TelemetrySnapshot};
pub use widget::configure_tui_logger_widget;
