//! Structured `tracing` instrumentation and `ratatui`/`tui-logger` telemetry bridge for `vstrem`.

mod config;
mod dashboard_state;
mod dashboard_view;
mod error;
mod filter;
mod kitty_tui;
mod metrics_ring;
mod palette;
mod pipeline;
mod scrub;
mod scrub_ansi;
mod widget;

pub use config::{OutputMode, TelemetryConfig};
pub use dashboard_state::{SnapshotMetrics, TelemetrySnapshot, TuiDashboardState, TuiKeyAction};
pub use dashboard_view::render_dashboard;
pub use error::TelemetryError;
pub use filter::{FilterSpec, LogLevel, TargetDirective};
pub use kitty_tui::{format_frame_sparkline, matches_log_query, render_kitty_tui_header};
pub use metrics_ring::FrameMetricsRing;
pub use palette::{TelemetryPalette, lab_to_ansi, lab_to_tui};
pub use pipeline::{TelemetryReloadHandle, build_subscriber, init_global_telemetry};
pub use scrub::scrub_sensitive_log_text;
pub use widget::configure_tui_logger_widget;
