//! Solarized `ratatui` + `TuiLoggerSmartWidget` dashboard renderer derived strictly from tokens.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use tui_logger::{TuiLoggerSmartWidget, TuiWidgetState};

use super::palette::{TelemetryPalette, lab_to_tui};
use super::snapshot::TelemetrySnapshot;

/// Renders the complete Solarized `vstrem` telemetry cockpit:
/// - Real-time status header (`.vrm`, FPS/frame-time, OSC & `PipeWire`, camera, emotion, wind, CIELAB swatch)
/// - Interactive [`TuiLoggerSmartWidget`] body for per-crate navigation and dynamic level filtering.
pub fn render_dashboard(
    frame: &mut Frame<'_>,
    palette: &TelemetryPalette,
    snapshot: &TelemetrySnapshot,
    logger_state: &TuiWidgetState,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(6)])
        .split(frame.area());

    let lines = vec![
        header_line_status(palette, snapshot),
        header_line_scene(palette, snapshot),
        header_line_cielab(palette, snapshot),
    ];
    let header = Paragraph::new(lines).style(palette.surface_style()).block(
        Block::default()
            .title(" vstrem telemetry ")
            .borders(Borders::ALL)
            .border_style(palette.border_style()),
    );
    frame.render_widget(header, chunks[0]);

    let smart_logger = TuiLoggerSmartWidget::default()
        .style_error(palette.error_style())
        .style_warn(palette.warn_style())
        .style_info(palette.info_style())
        .style_debug(palette.debug_style())
        .style_trace(palette.trace_style())
        .border_style(palette.border_style())
        .title_log(" Logs ")
        .title_target(" Targets ")
        .state(logger_state);
    frame.render_widget(smart_logger, chunks[1]);
}

pub fn header_line_status<'a>(
    palette: &TelemetryPalette,
    snapshot: &'a TelemetrySnapshot,
) -> Line<'a> {
    let (pw_text, pw_style) = if snapshot.pipewire_active {
        ("active", palette.info_style())
    } else {
        ("idle", palette.muted_style())
    };
    Line::from(vec![
        Span::styled("VRM: ", palette.muted_style()),
        Span::styled(snapshot.avatar_label.as_str(), palette.info_style()),
        Span::styled(" | FPS: ", palette.muted_style()),
        Span::styled(
            format!("{:.1} ({:.2}ms)", snapshot.fps, snapshot.frame_time_ms),
            palette.base_style(),
        ),
        Span::styled(" | OSC: ", palette.muted_style()),
        Span::styled(snapshot.osc_label.as_str(), palette.debug_style()),
        Span::styled(" | PipeWire: ", palette.muted_style()),
        Span::styled(pw_text, pw_style),
    ])
}

pub fn header_line_scene<'a>(
    palette: &TelemetryPalette,
    snapshot: &'a TelemetrySnapshot,
) -> Line<'a> {
    Line::from(vec![
        Span::styled("Cam: ", palette.muted_style()),
        Span::styled(
            format!(
                "{} ({})",
                snapshot.camera_preset_label, snapshot.aspect_label
            ),
            palette.base_style(),
        ),
        Span::styled(" | Expr: ", palette.muted_style()),
        Span::styled(snapshot.emotion_label, palette.warn_style()),
        Span::styled(" | Wind: ", palette.muted_style()),
        Span::styled(snapshot.wind_label.as_str(), palette.base_style()),
        Span::styled(" | FX: ", palette.muted_style()),
        Span::styled(snapshot.active_fx_count.to_string(), palette.info_style()),
        Span::styled(" | IPC: ", palette.muted_style()),
        Span::styled(
            snapshot.ipc_commands_total.to_string(),
            palette.muted_style(),
        ),
    ])
}

pub fn header_line_cielab<'a>(
    palette: &TelemetryPalette,
    snapshot: &'a TelemetrySnapshot,
) -> Line<'a> {
    let lab = snapshot.ambient_lab;
    let swatch_style = Style::default().fg(lab_to_tui(lab));
    Line::from(vec![
        Span::styled("CIELAB: ", palette.muted_style()),
        Span::styled(
            format!("L*={:.1} a*={:.1} b*={:.1} ", lab.l(), lab.a(), lab.b()),
            palette.base_style(),
        ),
        Span::styled("████", swatch_style),
        Span::styled(
            "  [q:quit arrows:nav +/-:level h:hide f:focus]",
            palette.muted_style(),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use tui_logger::TuiWidgetState;
    use vstrem_tokens::TelemetryTokens;

    use super::{TelemetryPalette, TelemetrySnapshot, render_dashboard};

    #[test]
    fn renders_default_dashboard_into_test_backend() -> Result<(), core::convert::Infallible> {
        let palette = TelemetryPalette::from_tokens(&TelemetryTokens::solarized_dark());
        let snapshot = TelemetrySnapshot::default();
        let state = TuiWidgetState::new();
        let mut terminal = Terminal::new(TestBackend::new(80, 14))?;
        terminal.draw(|frame| render_dashboard(frame, &palette, &snapshot, &state))?;
        let buf = terminal.backend().buffer();
        let text: String = buf
            .content
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(text.contains("vstrem telemetry"));
        Ok(())
    }
}
