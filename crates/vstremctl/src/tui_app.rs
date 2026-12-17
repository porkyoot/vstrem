//! Interactive Solarized `ratatui` TUI loop for `vstremctl tui` over persistent Unix IPC.

use std::io::stdout;
use std::path::Path;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use vstrem_ipc::{IpcClient, IpcCommand, IpcRequest, IpcResponse, TelemetryLogEntry};
use vstrem_telemetry::{
    DEFAULT_LOG_RING_CAPACITY, DaemonLogEntry, LogLevel, SnapshotMetrics, TelemetryPalette,
    TelemetrySnapshot, TuiDashboardState, TuiKeyAction, render_dashboard_with_logs,
    scrub_sensitive_log_text,
};
use vstrem_tokens::TelemetryTokens;

const KEY_BINDINGS: [(KeyCode, TuiKeyAction); 14] = [
    (KeyCode::Char('q'), TuiKeyAction::Quit),
    (KeyCode::Char(' '), TuiKeyAction::Space),
    (KeyCode::Up, TuiKeyAction::Up),
    (KeyCode::Down, TuiKeyAction::Down),
    (KeyCode::Left, TuiKeyAction::Left),
    (KeyCode::Right, TuiKeyAction::Right),
    (KeyCode::Char('+'), TuiKeyAction::Plus),
    (KeyCode::Char('-'), TuiKeyAction::Minus),
    (KeyCode::Char('h'), TuiKeyAction::ToggleHideOff),
    (KeyCode::Char('f'), TuiKeyAction::FocusTarget),
    (KeyCode::PageUp, TuiKeyAction::PageUp),
    (KeyCode::PageDown, TuiKeyAction::PageDown),
    (KeyCode::Esc, TuiKeyAction::Escape),
    (KeyCode::Char('e'), TuiKeyAction::ExportLogs),
];

/// Maps a terminal [`KeyCode`] to a pure [`TuiKeyAction`].
#[must_use]
pub fn map_key_code(code: KeyCode) -> Option<TuiKeyAction> {
    KEY_BINDINGS
        .iter()
        .find_map(|(k, action)| (*k == code).then_some(*action))
}

/// Runs the interactive Solarized TUI dashboard polling `vstrem` over a persistent Unix socket.
///
/// # Errors
///
/// Returns an error string if terminal initialization or rendering fails.
pub async fn run_tui(socket_path: &Path) -> Result<(), String> {
    enable_raw_mode().map_err(|e| e.to_string())?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen).map_err(|e| e.to_string())?;
    let backend = CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend).map_err(|e| e.to_string())?;

    let result = run_tui_loop(&mut terminal, socket_path).await;
    restore_terminal(&mut terminal);
    result
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>) {
    if let Err(err) = disable_raw_mode() {
        tracing::warn!(error = %err, "disable_raw_mode_failed");
    }
    if let Err(err) = execute!(terminal.backend_mut(), LeaveAlternateScreen) {
        tracing::warn!(error = %err, "leave_alt_screen_failed");
    }
    if let Err(err) = terminal.show_cursor() {
        tracing::warn!(error = %err, "show_cursor_failed");
    }
}

struct RemoteFeedState {
    client: Option<IpcClient>,
    since_seq: u64,
    logs: Vec<DaemonLogEntry>,
}

impl RemoteFeedState {
    const fn new() -> Self {
        Self {
            client: None,
            since_seq: 0,
            logs: Vec::new(),
        }
    }

    async fn poll(&mut self, socket_path: &Path, dash: &mut TuiDashboardState) {
        if self.client.is_none() {
            if let Ok(c) = IpcClient::connect(socket_path).await {
                self.client = Some(c);
                dash.status_banner = Some("connected".to_owned());
            } else {
                dash.status_banner = Some("reconnecting...".to_owned());
                return;
            }
        }
        let Some(client) = &mut self.client else {
            return;
        };
        let req = IpcRequest::new(IpcCommand::GetTelemetryFeed {
            since_seq: self.since_seq,
        });
        match client.send(&req).await {
            Ok(IpcResponse::TelemetryFeed {
                state,
                metrics,
                entries,
                latest_seq,
            }) => {
                dash.ring.push(metrics.frame_time_ms);
                dash.snapshot = TelemetrySnapshot::from_app_state(
                    &state,
                    SnapshotMetrics {
                        fps: metrics.fps,
                        frame_time_ms: metrics.frame_time_ms,
                        pipewire_active: metrics.pipewire_active,
                        ipc_commands_total: metrics.ipc_commands_total,
                    },
                );
                self.push_entries(entries, latest_seq);
            }
            Ok(_) => {}
            Err(_) => {
                self.client = None;
                dash.status_banner = Some("reconnecting...".to_owned());
            }
        }
    }

    fn push_entries(&mut self, entries: Vec<TelemetryLogEntry>, latest_seq: u64) {
        for e in entries {
            self.logs.push(DaemonLogEntry {
                seq: e.seq,
                timestamp: e.timestamp,
                level: parse_level(&e.level),
                target: e.target,
                message: e.message,
            });
        }
        if self.logs.len() > DEFAULT_LOG_RING_CAPACITY {
            let excess = self.logs.len() - DEFAULT_LOG_RING_CAPACITY;
            self.logs.drain(0..excess);
        }
        if latest_seq > self.since_seq {
            self.since_seq = latest_seq;
        }
    }
}

fn parse_level(s: &str) -> LogLevel {
    match s {
        "trace" => LogLevel::Trace,
        "debug" => LogLevel::Debug,
        "warn" => LogLevel::Warn,
        "error" => LogLevel::Error,
        _ => LogLevel::Info,
    }
}

fn export_logs_scrubbed(logs: &[DaemonLogEntry]) -> String {
    let raw = logs
        .iter()
        .map(DaemonLogEntry::display_line)
        .collect::<Vec<_>>()
        .join("\n");
    let scrubbed = scrub_sensitive_log_text(&raw);
    let path = std::env::temp_dir().join("vstrem-tui-export.log");
    match std::fs::write(&path, scrubbed) {
        Ok(()) => format!("exported {}", path.display()),
        Err(err) => format!("export failed: {err}"),
    }
}

async fn run_tui_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    socket_path: &Path,
) -> Result<(), String> {
    let palette = TelemetryPalette::from_tokens(&TelemetryTokens::solarized_dark());
    let mut dash = TuiDashboardState::default();
    let mut feed = RemoteFeedState::new();

    while !dash.should_quit {
        feed.poll(socket_path, &mut dash).await;

        terminal
            .draw(|frame| render_dashboard_with_logs(frame, &palette, &dash, &feed.logs))
            .map_err(|e| e.to_string())?;

        if event::poll(Duration::from_millis(100)).map_err(|e| e.to_string())?
            && let Event::Key(key) = event::read().map_err(|e| e.to_string())?
            && let Some(action) = map_key_code(key.code)
        {
            if action == TuiKeyAction::ExportLogs {
                dash.status_banner = Some(export_logs_scrubbed(&feed.logs));
            } else if let Some(ev) = dash.reduce_action(action) {
                tracing::trace!(?ev, "tui_widget_action");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyCode;
    use vstrem_telemetry::TuiKeyAction;

    use super::map_key_code;

    #[test]
    fn maps_navigation_export_and_quit_key_codes() {
        assert_eq!(map_key_code(KeyCode::Char('q')), Some(TuiKeyAction::Quit));
        assert_eq!(
            map_key_code(KeyCode::Char('e')),
            Some(TuiKeyAction::ExportLogs)
        );
        assert_eq!(map_key_code(KeyCode::PageUp), Some(TuiKeyAction::PageUp));
        assert_eq!(map_key_code(KeyCode::Esc), Some(TuiKeyAction::Escape));
        assert_eq!(map_key_code(KeyCode::Tab), None);
    }
}
