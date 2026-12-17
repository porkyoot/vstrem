//! Pure TUI key reducer and dashboard state container.

use tui_logger::TuiWidgetEvent;
use vstrem_tokens::{LabColor, TelemetryTokens};

use super::metrics_ring::FrameMetricsRing;
use super::snapshot::TelemetrySnapshot;

/// Pure keyboard action fed into [`TuiDashboardState::reduce_action`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TuiKeyAction {
    /// Exit the TUI cockpit.
    Quit,
    /// Toggle display of log targets (`Space`).
    Space,
    /// Select previous crate target (`Up`).
    Up,
    /// Select next crate target (`Down`).
    Down,
    /// Decrease target display level (`Left`).
    Left,
    /// Increase target display level (`Right`).
    Right,
    /// Increase capture level (`+`).
    Plus,
    /// Decrease capture level (`-`).
    Minus,
    /// Toggle hiding of targets set to `Off` (`h`).
    ToggleHideOff,
    /// Toggle focus on selected target (`f`).
    FocusTarget,
    /// Scroll log pane up (`PageUp`).
    PageUp,
    /// Scroll log pane down (`PageDown`).
    PageDown,
    /// Return to live tail mode (`Esc`).
    Escape,
    /// Export visible daemon logs to a local scrubbed file (`e`).
    ExportLogs,
}

const ACTION_BINDINGS: [(TuiKeyAction, TuiWidgetEvent); 12] = [
    (TuiKeyAction::Space, TuiWidgetEvent::SpaceKey),
    (TuiKeyAction::Up, TuiWidgetEvent::UpKey),
    (TuiKeyAction::Down, TuiWidgetEvent::DownKey),
    (TuiKeyAction::Left, TuiWidgetEvent::LeftKey),
    (TuiKeyAction::Right, TuiWidgetEvent::RightKey),
    (TuiKeyAction::Plus, TuiWidgetEvent::PlusKey),
    (TuiKeyAction::Minus, TuiWidgetEvent::MinusKey),
    (TuiKeyAction::ToggleHideOff, TuiWidgetEvent::HideKey),
    (TuiKeyAction::FocusTarget, TuiWidgetEvent::FocusKey),
    (TuiKeyAction::PageUp, TuiWidgetEvent::PrevPageKey),
    (TuiKeyAction::PageDown, TuiWidgetEvent::NextPageKey),
    (TuiKeyAction::Escape, TuiWidgetEvent::EscapeKey),
];

/// Pure state container for the Solarized `ratatui` + `tui-logger` dashboard.
#[derive(Debug, Clone, PartialEq)]
pub struct TuiDashboardState {
    /// Latest header telemetry snapshot.
    pub snapshot: TelemetrySnapshot,
    /// Rolling frame-time ring buffer.
    pub ring: FrameMetricsRing,
    /// Whether the user requested to quit the TUI.
    pub should_quit: bool,
    /// Fallback CIELAB accent color when no light sample is active.
    pub accent_lab: LabColor,
    /// Minimum level filter for remote daemon logs (`None` = show all).
    pub min_level: Option<super::filter::LogLevel>,
    /// Scroll offset from the bottom of the remote daemon log list (`0` = live tail).
    pub scroll_back: usize,
    /// Optional status message shown in the header (e.g. export path or reconnect state).
    pub status_banner: Option<String>,
}

impl Default for TuiDashboardState {
    fn default() -> Self {
        Self {
            snapshot: TelemetrySnapshot::default(),
            ring: FrameMetricsRing::new(60),
            should_quit: false,
            accent_lab: TelemetryTokens::solarized_dark().info,
            min_level: None,
            scroll_back: 0,
            status_banner: None,
        }
    }
}

impl TuiDashboardState {
    /// Pure key-event reducer returning an optional `tui-logger` widget transition.
    pub fn reduce_action(&mut self, action: TuiKeyAction) -> Option<TuiWidgetEvent> {
        match action {
            TuiKeyAction::Quit => {
                self.should_quit = true;
                return None;
            }
            TuiKeyAction::PageUp => self.scroll_back = self.scroll_back.saturating_add(5),
            TuiKeyAction::PageDown => self.scroll_back = self.scroll_back.saturating_sub(5),
            TuiKeyAction::Escape => self.scroll_back = 0,
            TuiKeyAction::Plus => self.min_level = Some(cycle_level(self.min_level, true)),
            TuiKeyAction::Minus => self.min_level = Some(cycle_level(self.min_level, false)),
            _ => {}
        }
        ACTION_BINDINGS
            .iter()
            .find_map(|(k, ev)| (*k == action).then_some(*ev))
    }
}

const fn cycle_level(
    current: Option<super::filter::LogLevel>,
    more_verbose: bool,
) -> super::filter::LogLevel {
    use super::filter::LogLevel;
    match (current, more_verbose) {
        (None | Some(LogLevel::Debug | LogLevel::Trace), true) => LogLevel::Trace,
        (None | Some(LogLevel::Trace | LogLevel::Debug), false) | (Some(LogLevel::Warn), true) => {
            LogLevel::Info
        }
        (Some(LogLevel::Error), true) | (Some(LogLevel::Info), false) => LogLevel::Warn,
        (Some(LogLevel::Info), true) => LogLevel::Debug,
        (Some(LogLevel::Warn | LogLevel::Error), false) => LogLevel::Error,
    }
}

#[cfg(test)]
mod tests {
    use super::{TuiDashboardState, TuiKeyAction};

    #[test]
    fn quit_action_sets_flag_without_widget_event() {
        let mut dash = TuiDashboardState::default();
        assert!(!dash.should_quit);
        assert_eq!(dash.reduce_action(TuiKeyAction::Quit), None);
        assert!(dash.should_quit);
    }
}
