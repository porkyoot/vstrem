//! Interactive Solarized `ratatui` + `TuiLoggerSmartWidget` TUI loop for `vstremctl tui`.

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
use tui_logger::TuiWidgetState;
use vstrem_ipc::{IpcCommand, IpcRequest, IpcResponse, send_request};
use vstrem_telemetry::{
    SnapshotMetrics, TelemetryPalette, TelemetrySnapshot, TuiDashboardState, TuiKeyAction,
    render_dashboard,
};
use vstrem_tokens::TelemetryTokens;

const KEY_BINDINGS: [(KeyCode, TuiKeyAction); 13] = [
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
];

/// Maps a terminal [`KeyCode`] to a pure [`TuiKeyAction`].
#[must_use]
pub fn map_key_code(code: KeyCode) -> Option<TuiKeyAction> {
    KEY_BINDINGS
        .iter()
        .find_map(|(k, action)| (*k == code).then_some(*action))
}

/// Runs the interactive Solarized TUI dashboard polling `vstrem` status over `socket_path`.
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

async fn run_tui_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    socket_path: &Path,
) -> Result<(), String> {
    let palette = TelemetryPalette::from_tokens(&TelemetryTokens::solarized_dark());
    let mut dash = TuiDashboardState::default();
    let logger_state = TuiWidgetState::new();

    while !dash.should_quit {
        if let Ok(IpcResponse::Status { state, metrics }) =
            send_request(socket_path, &IpcRequest::new(IpcCommand::GetStatus)).await
        {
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
        }

        terminal
            .draw(|frame| render_dashboard(frame, &palette, &dash.snapshot, &logger_state))
            .map_err(|e| e.to_string())?;

        if event::poll(Duration::from_millis(100)).map_err(|e| e.to_string())?
            && let Event::Key(key) = event::read().map_err(|e| e.to_string())?
            && let Some(action) = map_key_code(key.code)
            && let Some(widget_event) = dash.reduce_action(action)
        {
            logger_state.transition(widget_event);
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
    fn maps_navigation_and_quit_key_codes() {
        assert_eq!(map_key_code(KeyCode::Char('q')), Some(TuiKeyAction::Quit));
        assert_eq!(map_key_code(KeyCode::PageUp), Some(TuiKeyAction::PageUp));
        assert_eq!(map_key_code(KeyCode::Esc), Some(TuiKeyAction::Escape));
        assert_eq!(map_key_code(KeyCode::Tab), None);
    }
}
