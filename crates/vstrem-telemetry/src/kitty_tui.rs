//! Pure Kitty-compatible TUI header formatter and zero-panic log search matcher (`screen-14`).

use super::dashboard_state::TelemetrySnapshot;
use super::metrics_ring::FrameMetricsRing;

const SPARK_BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Evaluates a user-typed search query against `line` without ever panicking.
///
/// Supports `|` alternation, `^` start anchor, `$` end anchor, `*` wildcard,
/// and case-insensitive substring matching.
#[must_use]
pub fn matches_log_query(query: &str, line: &str) -> bool {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return true;
    }
    let hay = line.to_ascii_lowercase();
    trimmed
        .split('|')
        .map(str::trim)
        .filter(|alt| !alt.is_empty())
        .any(|alt| match_single_clause(&alt.to_ascii_lowercase(), &hay))
}

fn match_single_clause(pat: &str, hay: &str) -> bool {
    let anchored_start = pat.starts_with('^');
    let anchored_end = pat.ends_with('$');
    let stripped_start = pat.strip_prefix('^').unwrap_or(pat);
    let body = stripped_start.strip_suffix('$').unwrap_or(stripped_start);
    if anchored_start && anchored_end {
        return wildcard_match(body, hay);
    }
    if anchored_start {
        return hay.split_once(' ').map_or_else(
            || wildcard_match(body, hay),
            |(head, _)| wildcard_match(body, head) || hay.starts_with(body),
        );
    }
    if anchored_end {
        return hay.ends_with(body);
    }
    if body.contains('*') {
        return wildcard_contains(body, hay);
    }
    hay.contains(body)
}

fn wildcard_contains(pat: &str, hay: &str) -> bool {
    let mut rest = hay;
    for part in pat.split('*').filter(|p| !p.is_empty()) {
        let Some(pos) = rest.find(part) else {
            return false;
        };
        rest = &rest[pos + part.len()..];
    }
    true
}

fn wildcard_match(pat: &str, text: &str) -> bool {
    if !pat.contains('*') {
        return pat == text;
    }
    let parts: Vec<&str> = pat.split('*').collect();
    if let (Some(first), Some(last)) = (parts.first(), parts.last())
        && (!text.starts_with(first) || !text.ends_with(last))
    {
        return false;
    }
    wildcard_contains(pat, text)
}

/// Formats a Unicode block sparkline from rolling frame-time samples (`▁`..`█`).
#[must_use]
pub fn format_frame_sparkline(ring: &FrameMetricsRing, max_bars: usize) -> String {
    let samples = ring.samples();
    if samples.is_empty() || max_bars == 0 {
        return "▁▁▁▁▁▁▁▁".to_owned();
    }
    let start = samples.len().saturating_sub(max_bars);
    samples[start..]
        .iter()
        .map(|&ms| {
            let norm = (ms / 33.3).clamp(0.0, 1.0);
            let idx = format!("{:.0}", norm * 7.0).parse::<usize>().unwrap_or(7);
            SPARK_BARS.get(idx).copied().unwrap_or('█')
        })
        .collect()
}

/// Renders the pinned Unicode rounded TUI header (`╭───╮`) for 1:1 parity with `vstrem --tui`.
#[must_use]
pub fn render_kitty_tui_header(
    snapshot: &TelemetrySnapshot,
    ring: &FrameMetricsRing,
) -> Vec<String> {
    let pw = if snapshot.pipewire_active {
        "active"
    } else {
        "idle"
    };
    let spark = format_frame_sparkline(ring, 12);
    let line1 = format!(
        "│ VRM: {} | FPS: {:.1} ({:.2}ms) {} | OSC: {} │",
        snapshot.avatar_label, snapshot.fps, snapshot.frame_time_ms, spark, snapshot.osc_label
    );
    let line2 = format!(
        "│ PipeWire: {} | Cam: {} ({}) | Expr: {} | FX: {} | IPC: {} │",
        pw,
        snapshot.camera_preset_label,
        snapshot.aspect_label,
        snapshot.emotion_label,
        snapshot.active_fx_count,
        snapshot.ipc_commands_total
    );
    vec![
        "╭─── vstrem telemetry (Kitty TUI) ───────────────────────────────────────────╮".to_owned(),
        line1,
        line2,
        "╰────────────────────────────────────────────────────────────────────────────╯".to_owned(),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::dashboard_state::{SnapshotMetrics, TelemetrySnapshot};
    use super::super::metrics_ring::FrameMetricsRing;
    use super::{format_frame_sparkline, matches_log_query, render_kitty_tui_header};
    use vstrem_domain::AppState;

    #[test]
    fn query_matcher_handles_empty_anchors_alternation_and_wildcards_without_panic() {
        assert!(matches_log_query("", "anything"));
        assert!(matches_log_query("   ", "anything"));
        assert!(matches_log_query("WARN|ERR", "2026 warn pipewire"));
        assert!(!matches_log_query("ERROR|FATAL", "2026 info pipewire"));
        assert!(matches_log_query("^info", "INFO osc ready"));
        assert!(matches_log_query("^info osc", "INFO osc ready"));
        assert!(!matches_log_query("^osc", "INFO osc ready"));
        assert!(matches_log_query("ready$", "INFO osc ready"));
        assert!(!matches_log_query("osc$", "INFO osc ready"));
        assert!(matches_log_query("pipe*ab24", "pipewire dma-buf AB24"));
        assert!(!matches_log_query("pipe*missing", "pipewire dma-buf AB24"));
        assert!(!matches_log_query("^info$", "INFO osc"));
        assert!(matches_log_query("^info*ok$", "info osc ok"));
        assert!(!matches_log_query("^info*missing$", "info osc ok"));
        assert!(!matches_log_query("^info*ok$", "xx info ok"));
        assert!(!matches_log_query("^missing*ok$", "info osc ok"));
        // Malformed regex-like characters never panic
        assert!(!matches_log_query("[unclosed(", "info ok"));
    }

    #[test]
    fn kitty_tui_header_uses_unicode_box_and_sparkline() {
        let empty = FrameMetricsRing::new(4);
        assert_eq!(format_frame_sparkline(&empty, 8), "▁▁▁▁▁▁▁▁");
        let mut ring = FrameMetricsRing::new(16);
        ring.push(8.3);
        ring.push(16.6);
        ring.push(33.3);
        assert_eq!(format_frame_sparkline(&ring, 0), "▁▁▁▁▁▁▁▁");
        let spark = format_frame_sparkline(&ring, 8);
        assert_eq!(spark, "▃▄█");
        let snap = TelemetrySnapshot::from_app_state(
            &AppState::default(),
            SnapshotMetrics {
                fps: 120.0,
                frame_time_ms: 8.33,
                pipewire_active: true,
                ipc_commands_total: 42,
            },
        );
        let lines = render_kitty_tui_header(&snap, &ring);
        assert_eq!(lines.len(), 4);
        assert!(lines[0].starts_with('╭'));
        assert!(lines[3].starts_with('╰'));
        assert!(lines[1].contains("120.0"));
        assert!(lines[2].contains("PipeWire: active"));
    }
}
