//! Global persistent Navigation Rail chrome state, theme mode, `PiP` anchor, and staging actions.

use serde::{Deserialize, Serialize};

use super::navigation::StudioRoute;

/// Active Solarized perceptual theme mode toggleable from the Navigation Rail footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    /// Solarized Dark (`Base03` backdrop, default).
    #[default]
    SolarizedDark,
    /// Solarized Light (`Base3` backdrop).
    SolarizedLight,
}

impl ThemeMode {
    /// Toggles between Solarized Dark and Solarized Light.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::SolarizedDark => Self::SolarizedLight,
            Self::SolarizedLight => Self::SolarizedDark,
        }
    }
}

/// Anchor corner for the draggable floating Live Stream Picture-in-Picture (`PiP`) Monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PipAnchorCorner {
    /// Top-left corner of the stage workspace.
    TopLeft,
    /// Top-right corner of the stage workspace.
    TopRight,
    /// Bottom-left corner of the stage workspace.
    BottomLeft,
    /// Bottom-right corner of the stage workspace (default).
    #[default]
    BottomRight,
}

/// Global persistent Navigation Rail and shell chrome state (`SITE.md` Section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct RailShellState {
    /// Currently active 2-level route across the 14 studio screens.
    pub route: StudioRoute,
    /// Master `PipeWire` `DMA-BUF` virtual camera output toggle (Secondary Green when ON).
    pub virtual_camera_enabled: bool,
    /// Whether the collapsible Supporting Inspector pane is currently collapsed.
    pub inspector_collapsed: bool,
    /// Active Solarized theme mode (`Dark` / `Light`).
    pub theme_mode: ThemeMode,
    /// Docked corner of the draggable Live Stream `PiP` Monitor.
    pub pip_anchor_corner: PipAnchorCorner,
}

/// Atomic Safe-Stream Staging actions triggered from the `StagingCommitBar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StagingAction {
    /// Revert the sandbox draft back to the active on-air live configuration.
    DiscardDraft,
    /// Atomically promote the sandbox draft to the on-air live configuration.
    CommitToLive,
}

#[cfg(test)]
mod tests {
    use super::{PipAnchorCorner, RailShellState, StagingAction, ThemeMode};
    use crate::navigation::StudioRoute;

    #[test]
    fn rail_shell_defaults_and_theme_toggle_work() {
        assert_eq!(ThemeMode::SolarizedDark.toggle(), ThemeMode::SolarizedLight);
        assert_eq!(ThemeMode::SolarizedLight.toggle(), ThemeMode::SolarizedDark);

        let shell = RailShellState::default();
        assert_eq!(shell.route, StudioRoute::LiveStudio);
        assert!(!shell.virtual_camera_enabled);
        assert!(!shell.inspector_collapsed);
        assert_eq!(shell.theme_mode, ThemeMode::SolarizedDark);
        assert_eq!(shell.pip_anchor_corner, PipAnchorCorner::BottomRight);
        assert_ne!(StagingAction::DiscardDraft, StagingAction::CommitToLive);
    }
}
