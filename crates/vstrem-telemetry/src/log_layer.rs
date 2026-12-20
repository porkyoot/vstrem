//! Lightweight `tracing_subscriber::Layer` capturing events into [`DaemonLogRing`].

use std::fmt;

use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;

use super::filter::LogLevel;
use super::log_ring::DaemonLogRing;

/// Lightweight `tracing_subscriber::Layer` recording events into a [`DaemonLogRing`].
#[derive(Debug, Clone)]
pub struct DaemonLogLayer {
    ring: DaemonLogRing,
}

impl DaemonLogLayer {
    /// Creates a new [`DaemonLogLayer`] backed by `ring`.
    #[must_use]
    pub const fn new(ring: DaemonLogRing) -> Self {
        Self { ring }
    }
}

#[derive(Default)]
struct MessageVisitor {
    message: String,
    fields: Vec<String>,
}

impl Visit for MessageVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        use std::fmt::Write;
        let mut raw = String::new();
        let _ = write!(&mut raw, "{value:?}");
        if field.name() == "message" {
            self.message = raw;
        } else {
            self.fields.push(format!("{}={raw}", field.name()));
        }
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "message" {
            value.clone_into(&mut self.message);
        } else {
            self.fields.push(format!("{}={value}", field.name()));
        }
    }
}

impl MessageVisitor {
    fn into_text(self) -> String {
        if self.fields.is_empty() {
            return self.message;
        }
        if self.message.is_empty() {
            return self.fields.join(" ");
        }
        format!("{} {}", self.message, self.fields.join(" "))
    }
}

impl<S: Subscriber> Layer<S> for DaemonLogLayer {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let mut visitor = MessageVisitor::default();
        event.record(&mut visitor);
        let meta = event.metadata();
        self.ring.push(
            map_level(*meta.level()),
            meta.target(),
            &visitor.into_text(),
        );
    }
}

const fn map_level(level: Level) -> LogLevel {
    match level {
        Level::ERROR => LogLevel::Error,
        Level::WARN => LogLevel::Warn,
        Level::INFO => LogLevel::Info,
        Level::DEBUG => LogLevel::Debug,
        Level::TRACE => LogLevel::Trace,
    }
}

#[cfg(test)]
mod tests {
    use tracing_subscriber::Registry;
    use tracing_subscriber::layer::SubscriberExt;

    use super::DaemonLogLayer;
    use crate::filter::LogLevel;
    use crate::log_ring::DaemonLogRing;

    #[test]
    fn layer_captures_tracing_events_into_ring() {
        let ring = DaemonLogRing::new(16);
        let sub = Registry::default().with(DaemonLogLayer::new(ring.clone()));
        tracing::subscriber::with_default(sub, || {
            tracing::info!(port = 39539, "osc_ready");
        });
        let entries = ring.snapshot();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].level, LogLevel::Info);
        assert!(entries[0].message.contains("osc_ready"));
        assert!(entries[0].message.contains("port=39539"));
    }
}
