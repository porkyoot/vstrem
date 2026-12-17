//! Solarized `ratatui` daemon log stream renderer for `vstremctl tui`.

use ratatui::layout;
use ratatui::text::{Line, Span};
use ratatui::widgets;

use super::dashboard_state::TuiDashboardState;
use super::dashboard_view;
use super::filter::LogLevel;
use super::log_ring::DaemonLogEntry;
use super::palette::TelemetryPalette;

/// Renders the Solarized telemetry cockpit backed by real daemon [`DaemonLogEntry`] records
/// streamed over persistent IPC (`vstremctl tui`).
pub fn render_dashboard_with_logs(
    frame: &mut ratatui::Frame<'_>,
    palette: &TelemetryPalette,
    dash: &TuiDashboardState,
    entries: &[DaemonLogEntry],
) {
    let chunks = layout::Layout::default()
        .direction(layout::Direction::Vertical)
        .constraints([layout::Constraint::Length(5), layout::Constraint::Min(6)])
        .split(frame.area());

    let lines = vec![
        dashboard_view::header_line_status(palette, &dash.snapshot),
        dashboard_view::header_line_scene(palette, &dash.snapshot),
        dashboard_view::header_line_cielab(palette, &dash.snapshot),
    ];
    let title = dash.status_banner.as_deref().map_or_else(
        || " vstrem telemetry (live daemon) ".to_owned(),
        |b| format!(" vstrem telemetry — {b} "),
    );
    let header = widgets::Paragraph::new(lines)
        .style(palette.surface_style())
        .block(
            widgets::Block::default()
                .title(title)
                .borders(widgets::Borders::ALL)
                .border_style(palette.border_style()),
        );
    frame.render_widget(header, chunks[0]);
    render_log_pane(
        frame,
        RemoteLogPane {
            area: chunks[1],
            palette,
            dash,
            entries,
        },
    );
}

#[derive(Clone, Copy)]
struct RemoteLogPane<'a> {
    area: layout::Rect,
    palette: &'a TelemetryPalette,
    dash: &'a TuiDashboardState,
    entries: &'a [DaemonLogEntry],
}

fn render_log_pane(frame: &mut ratatui::Frame<'_>, pane: RemoteLogPane<'_>) {
    let filtered: Vec<&DaemonLogEntry> = pane
        .entries
        .iter()
        .filter(|e| level_matches(e.level, pane.dash.min_level))
        .collect();
    let body_h = usize::from(pane.area.height.saturating_sub(2)).max(1);
    let total = filtered.len();
    let end = total.saturating_sub(pane.dash.scroll_back);
    let start = end.saturating_sub(body_h);
    let log_lines: Vec<Line<'_>> = if total == 0 {
        vec![Line::from(Span::styled(
            "Waiting for daemon log events...",
            pane.palette.muted_style(),
        ))]
    } else {
        filtered[start..end]
            .iter()
            .map(|e| format_daemon_log_line(pane.palette, e))
            .collect()
    };
    let logs = widgets::Paragraph::new(log_lines)
        .style(pane.palette.surface_style())
        .block(
            widgets::Block::default()
                .title(" Daemon Logs [e:export PgUp/PgDn:scroll +/-:level q:quit] ")
                .borders(widgets::Borders::ALL)
                .border_style(pane.palette.border_style()),
        );
    frame.render_widget(logs, pane.area);
}

const fn level_rank(level: LogLevel) -> u8 {
    match level {
        LogLevel::Error => 0,
        LogLevel::Warn => 1,
        LogLevel::Info => 2,
        LogLevel::Debug => 3,
        LogLevel::Trace => 4,
    }
}

const fn level_matches(entry: LogLevel, min_level: Option<LogLevel>) -> bool {
    match min_level {
        None => true,
        Some(min) => level_rank(entry) <= level_rank(min),
    }
}

fn format_daemon_log_line<'a>(palette: &TelemetryPalette, entry: &'a DaemonLogEntry) -> Line<'a> {
    let style = match entry.level {
        LogLevel::Error => palette.error_style(),
        LogLevel::Warn => palette.warn_style(),
        LogLevel::Info => palette.info_style(),
        LogLevel::Debug => palette.debug_style(),
        LogLevel::Trace => palette.trace_style(),
    };
    Line::from(vec![
        Span::styled(format!("{} ", entry.timestamp), palette.muted_style()),
        Span::styled(
            format!("{:<5} ", entry.level.as_directive().to_ascii_uppercase()),
            style,
        ),
        Span::styled(format!("[{}] ", entry.target), palette.debug_style()),
        Span::styled(entry.message.as_str(), palette.base_style()),
    ])
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::super::dashboard_state::TuiDashboardState;
    use super::super::filter::LogLevel;
    use super::super::log_ring::DaemonLogEntry;
    use super::super::palette::TelemetryPalette;
    use super::render_dashboard_with_logs;

    #[test]
    fn renders_remote_daemon_logs_into_test_backend() -> Result<(), core::convert::Infallible> {
        let palette =
            TelemetryPalette::from_tokens(&vstrem_tokens::TelemetryTokens::solarized_dark());
        let mut dash = TuiDashboardState {
            min_level: Some(LogLevel::Info),
            ..TuiDashboardState::default()
        };
        dash.status_banner = Some("connected".to_owned());
        let entries = vec![DaemonLogEntry {
            seq: 1,
            timestamp: "12:00:00.000".to_owned(),
            level: LogLevel::Info,
            target: "vstrem".to_owned(),
            message: "daemon_started".to_owned(),
        }];
        let mut terminal = Terminal::new(TestBackend::new(90, 14))?;
        terminal.draw(|frame| {
            render_dashboard_with_logs(frame, &palette, &dash, &entries);
        })?;
        let buf = terminal.backend().buffer();
        let text: String = buf
            .content
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(text.contains("daemon_started"));
        assert!(text.contains("connected"));
        Ok(())
    }
}
