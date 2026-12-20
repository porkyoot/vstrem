//! Kitty-compatible Solarized TUI & log terminal organism types (`screen-14`).

use serde::{Deserialize, Serialize};
use vstrem_domain::PipeWireTransportMode;
use vstrem_i18n::I18nKey;

use super::roles::{InteractionState, WidgetId};

/// Log-level filter chip selection for [`KittyCompatibleTuiLogTerminal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TuiLogFilterLevel {
    /// Show all log levels.
    #[default]
    All,
    /// Trace level.
    Trace,
    /// Debug level.
    Debug,
    /// Info level.
    Info,
    /// Warn level.
    Warn,
    /// Error level.
    Error,
}

/// A single selectable log entry inside [`KittyCompatibleTuiLogTerminal`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TuiLogEntry {
    /// Severity level for Solarized ANSI tinting and chip filtering.
    pub level: TuiLogFilterLevel,
    /// Formatted log line.
    pub line: String,
    /// Whether this row is currently selected for `Copy Selected`.
    pub selected: bool,
}

/// Full-screen Kitty-compatible Solarized TUI & log terminal organism (`screen-14`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KittyCompatibleTuiLogTerminal {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible landmark label key.
    pub label: I18nKey,
    /// Active search/regex filter query.
    pub search_query: String,
    /// Active segmented level filter chip.
    pub filter_level: TuiLogFilterLevel,
    /// Pinned Unicode rounded TUI telemetry header lines (`╭───╮`).
    pub header_lines: Vec<String>,
    /// Virtualized log entries rendered in `Recursive Mono` on `Base03`.
    pub entries: Vec<TuiLogEntry>,
    /// Current interaction state.
    pub state: InteractionState,
}

struct LogSeed {
    level: TuiLogFilterLevel,
    line: &'static str,
    selected: bool,
}

/// Deterministic sample TUI log lines for Storybook `screen-14`.
fn sample_tui_entries() -> Vec<TuiLogEntry> {
    let rows = [
        LogSeed {
            level: TuiLogFilterLevel::Info,
            line: "13:52:01.104 INFO  vstrem_adapters::pipewire: stream connected",
            selected: false,
        },
        LogSeed {
            level: TuiLogFilterLevel::Debug,
            line: "13:52:01.218 DEBUG vstrem_adapters::osc_vmc: udp listener bound :39539",
            selected: true,
        },
        LogSeed {
            level: TuiLogFilterLevel::Trace,
            line: "13:52:01.302 TRACE vstrem_core::spring: solved 14 chains (0.19ms)",
            selected: false,
        },
        LogSeed {
            level: TuiLogFilterLevel::Warn,
            line: "13:52:01.410 WARN  vstrem_adapters::vrm: normalized 2 T-pose joints",
            selected: false,
        },
        LogSeed {
            level: TuiLogFilterLevel::Error,
            line: "13:52:01.512 ERROR vstrem_ipc::server: client disconnected (eof)",
            selected: false,
        },
    ];
    rows.into_iter()
        .map(|s| TuiLogEntry {
            level: s.level,
            line: s.line.to_owned(),
            selected: s.selected,
        })
        .collect()
}

/// Seed parameters for [`build_kitty_tui_terminal`].
#[derive(Debug, Clone, Copy)]
pub struct KittyTuiSeed {
    /// Widget ID.
    pub id: u64,
    /// Current frames per second.
    pub fps: u16,
    /// Incoming OSC port.
    pub osc_in_port: u16,
    /// Local IPC / WebSocket port.
    pub ipc_ws_port: u16,
    /// Whether `PipeWire` virtual camera toggle is active.
    pub pw_active: bool,
    /// Negotiated `PipeWire` frame transport mode.
    pub pw_mode: PipeWireTransportMode,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Builds the [`KittyCompatibleTuiLogTerminal`] organism from live telemetry parameters.
#[must_use]
pub fn build_kitty_tui_terminal(seed: KittyTuiSeed) -> KittyCompatibleTuiLogTerminal {
    let pw = if seed.pw_active && seed.pw_mode.is_active() {
        "active"
    } else {
        "idle"
    };
    let transport = if seed.pw_active && seed.pw_mode.is_zero_copy_dmabuf() {
        "DMA-BUF: zero-copy"
    } else if seed.pw_active && seed.pw_mode == PipeWireTransportMode::CpuShmRgba {
        "Transport: cpu-shm"
    } else {
        "Transport: idle"
    };
    let header_lines = vec![
        "╭─── vstrem telemetry (Kitty TUI) ───────────────────────────────────────────╮".to_owned(),
        format!(
            "│ FPS: {}.0 ▂▃▄▅▃▂ | OSC: :{} | PipeWire: {} │",
            seed.fps, seed.osc_in_port, pw
        ),
        format!("│ Cam: 16:9 | {} | IPC: :{} │", transport, seed.ipc_ws_port),
        "╰────────────────────────────────────────────────────────────────────────────╯".to_owned(),
    ];
    KittyCompatibleTuiLogTerminal {
        id: WidgetId(seed.id),
        label: I18nKey::System(vstrem_i18n::SystemI18nKey::TuiTerminalRole),
        search_query: String::new(),
        filter_level: TuiLogFilterLevel::All,
        header_lines,
        entries: sample_tui_entries(),
        state: seed.state,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::I18nKey;

    use super::{
        KittyCompatibleTuiLogTerminal, TuiLogEntry, TuiLogFilterLevel, sample_tui_entries,
    };
    use crate::roles::{InteractionState, WidgetId};

    #[test]
    fn tui_terminal_defaults_and_entries_construct_cleanly() {
        assert_eq!(sample_tui_entries().len(), 5);
        let term = KittyCompatibleTuiLogTerminal {
            id: WidgetId(1),
            label: I18nKey::ViewSystemLogs,
            search_query: String::new(),
            filter_level: TuiLogFilterLevel::default(),
            header_lines: vec!["╭───╮".to_owned()],
            entries: vec![TuiLogEntry {
                level: TuiLogFilterLevel::Info,
                line: "INFO ok".to_owned(),
                selected: false,
            }],
            state: InteractionState::Resting,
        };
        assert_eq!(term.filter_level, TuiLogFilterLevel::All);
        assert_eq!(term.entries.len(), 1);
    }
}
