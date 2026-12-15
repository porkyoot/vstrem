//! `ratatui` / `tui-logger` widget builder styled strictly via [`TelemetryPalette`].

use super::palette::TelemetryPalette;
use tui_logger::{TuiLoggerWidget, TuiWidgetState};

/// Constructs a [`TuiLoggerWidget`] styled exclusively from [`TelemetryPalette`].
#[must_use]
pub fn configure_tui_logger_widget<'a>(
    palette: &TelemetryPalette,
    state: &'a TuiWidgetState,
) -> TuiLoggerWidget<'a> {
    TuiLoggerWidget::default()
        .style(palette.base_style())
        .style_error(palette.error_style())
        .style_warn(palette.warn_style())
        .style_info(palette.info_style())
        .style_debug(palette.debug_style())
        .style_trace(palette.trace_style())
        .state(state)
}

#[cfg(test)]
mod tests {
    use super::{TelemetryPalette, configure_tui_logger_widget};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use tui_logger::TuiWidgetState;
    use vstrem_tokens::TelemetryTokens;

    #[test]
    fn renders_tui_logger_widget_headlessly_with_token_palette()
    -> Result<(), core::convert::Infallible> {
        let palette = TelemetryPalette::from_tokens(&TelemetryTokens::solarized_dark());
        let state = TuiWidgetState::new();
        let backend = TestBackend::new(40, 10);
        let mut terminal = Terminal::new(backend)?;
        terminal.draw(|frame| {
            let widget = configure_tui_logger_widget(&palette, &state);
            frame.render_widget(widget, frame.area());
        })?;
        assert_eq!(terminal.backend().buffer().area.width, 40);
        Ok(())
    }
}
