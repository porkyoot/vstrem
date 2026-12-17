//! Thread-safe bounded daemon log ring buffer.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use super::filter::LogLevel;
use super::scrub::scrub_sensitive_log_text;

/// Default maximum number of log entries retained in [`DaemonLogRing`].
pub const DEFAULT_LOG_RING_CAPACITY: usize = 512;

/// Structured scrubbed log entry stored in [`DaemonLogRing`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaemonLogEntry {
    /// Monotonic 1-based sequence number.
    pub seq: u64,
    /// UTC `HH:MM:SS.mmm` timestamp string.
    pub timestamp: String,
    /// Tracing severity level.
    pub level: LogLevel,
    /// Crate/module target path.
    pub target: String,
    /// Sanitized message and structured fields.
    pub message: String,
}

impl DaemonLogEntry {
    /// Formats this entry into a single concise display line.
    #[must_use]
    pub fn display_line(&self) -> String {
        format!(
            "{} {:<5} [{}] {}",
            self.timestamp,
            self.level.as_directive().to_ascii_uppercase(),
            self.target,
            self.message
        )
    }
}

#[derive(Debug)]
struct LogRingInner {
    capacity: usize,
    next_seq: u64,
    entries: VecDeque<DaemonLogEntry>,
}

/// Thread-safe bounded ring buffer capturing `tracing` events for `screen-14` and IPC streaming.
#[derive(Debug, Clone)]
pub struct DaemonLogRing {
    inner: Arc<Mutex<LogRingInner>>,
}

impl Default for DaemonLogRing {
    fn default() -> Self {
        Self::new(DEFAULT_LOG_RING_CAPACITY)
    }
}

impl DaemonLogRing {
    /// Creates a new [`DaemonLogRing`] retaining up to `capacity` entries (`>= 1`).
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        Self {
            inner: Arc::new(Mutex::new(LogRingInner {
                capacity: cap,
                next_seq: 1,
                entries: VecDeque::with_capacity(cap),
            })),
        }
    }

    /// Appends a new log event, scrubbing sensitive tokens and assigning a monotonic `seq`.
    pub fn push(&self, level: LogLevel, target: &str, message: &str) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let seq = guard.next_seq;
        guard.next_seq = guard.next_seq.saturating_add(1);
        if guard.entries.len() >= guard.capacity {
            guard.entries.pop_front();
        }
        guard.entries.push_back(DaemonLogEntry {
            seq,
            timestamp: format_utc_hms_ms(SystemTime::now()),
            level,
            target: scrub_sensitive_log_text(target),
            message: scrub_sensitive_log_text(message),
        });
    }

    /// Returns all entries with `seq > since_seq` along with the latest sequence number.
    #[must_use]
    pub fn since(&self, since_seq: u64) -> (Vec<DaemonLogEntry>, u64) {
        let Ok(guard) = self.inner.lock() else {
            return (Vec::new(), since_seq);
        };
        let latest = guard.next_seq.saturating_sub(1);
        let items = guard
            .entries
            .iter()
            .filter(|e| e.seq > since_seq)
            .cloned()
            .collect();
        (items, latest)
    }

    /// Returns a snapshot of all retained entries in chronological order.
    #[must_use]
    pub fn snapshot(&self) -> Vec<DaemonLogEntry> {
        self.since(0).0
    }

    /// Returns the latest assigned sequence number (`0` when empty).
    #[must_use]
    pub fn latest_seq(&self) -> u64 {
        self.inner
            .lock()
            .map_or(0, |guard| guard.next_seq.saturating_sub(1))
    }

    /// Exports all retained entries as newline-separated text scrubbed via [`scrub_sensitive_log_text`].
    #[must_use]
    pub fn export_scrubbed_text(&self) -> String {
        let joined = self
            .snapshot()
            .iter()
            .map(DaemonLogEntry::display_line)
            .collect::<Vec<_>>()
            .join("\n");
        scrub_sensitive_log_text(&joined)
    }
}

fn format_utc_hms_ms(now: SystemTime) -> String {
    let dur = now.duration_since(UNIX_EPOCH).unwrap_or_default();
    let total_secs = dur.as_secs();
    let day_secs = total_secs % 86_400;
    let h = day_secs / 3_600;
    let m = (day_secs % 3_600) / 60;
    let s = day_secs % 60;
    let ms = dur.subsec_millis();
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}

#[cfg(test)]
mod tests {
    use super::DaemonLogRing;
    use crate::filter::LogLevel;

    #[test]
    fn ring_records_monotonic_seq_evicts_old_and_scrubs_secrets() {
        let ring = DaemonLogRing::new(3);
        assert_eq!(ring.latest_seq(), 0);
        ring.push(LogLevel::Info, "vstrem", "first");
        ring.push(LogLevel::Warn, "vstrem", "Bearer secret-token-123");
        ring.push(LogLevel::Debug, "vstrem", "third");
        ring.push(LogLevel::Error, "vstrem", "fourth");

        assert_eq!(ring.latest_seq(), 4);
        let (since_2, latest) = ring.since(2);
        assert_eq!(latest, 4);
        assert_eq!(since_2.len(), 2);
        assert_eq!(since_2[0].seq, 3);
        assert_eq!(since_2[1].seq, 4);

        let snap = ring.snapshot();
        assert_eq!(snap.len(), 3);
        assert!(!snap[0].message.contains("secret-token-123"));
        assert!(snap[0].message.contains("<redacted>"));
        assert!(ring.export_scrubbed_text().contains("fourth"));
    }
}
