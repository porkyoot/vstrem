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

/// Diagnostic shader isolation view applied exclusively to `StagedTarget` (`screen-11`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ShaderDebugView {
    /// Full composite `MToon` render (always used for `LiveTarget`).
    #[default]
    FullRender,
    /// Isolates grazing Fresnel rim contour (`StagedTarget` diagnostic only).
    IsolateRim,
    /// Isolates cel-shading toon shadow cut (`StagedTarget` diagnostic only).
    IsolateShadow,
}

impl ShaderDebugView {
    /// Returns the segmented chip index (`0`, `1`, `2`) for `screen-11`.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::FullRender => 0,
            Self::IsolateRim => 1,
            Self::IsolateShadow => 2,
        }
    }
}

/// Pedestal turntable presentation state applied exclusively to `StagedTarget` on `screen-02`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TurntableState {
    /// Turntable rotation paused.
    #[default]
    Paused,
    /// Continuous slow `0.5x` rotation (`0.4 rad/s`).
    Playing05x,
    /// Continuous standard `1.0x` rotation (`0.8 rad/s`).
    Playing10x,
}

impl TurntableState {
    /// Toggles between paused and playing (`1.0x`).
    #[must_use]
    pub const fn toggle_play(self) -> Self {
        match self {
            Self::Paused => Self::Playing10x,
            Self::Playing05x | Self::Playing10x => Self::Paused,
        }
    }

    /// Returns the angular velocity in radians per second.
    #[must_use]
    pub const fn angular_velocity_rad_s(self) -> f32 {
        match self {
            Self::Paused => 0.0,
            Self::Playing05x => 0.4,
            Self::Playing10x => 0.8,
        }
    }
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
    /// Diagnostic `MToon` viewport isolation mode (`StagedTarget` only; never affects `LiveTarget`).
    pub shader_debug_view: ShaderDebugView,
    /// Pedestal turntable rotation state for `screen-02` (`StagedTarget` only).
    pub turntable: TurntableState,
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
    use super::{
        PipAnchorCorner, RailShellState, ShaderDebugView, StagingAction, ThemeMode, TurntableState,
    };
    use crate::navigation::StudioRoute;

    #[test]
    fn rail_shell_defaults_and_theme_toggle_work() {
        assert_eq!(ThemeMode::SolarizedDark.toggle(), ThemeMode::SolarizedLight);
        assert_eq!(ThemeMode::SolarizedLight.toggle(), ThemeMode::SolarizedDark);

        assert_eq!(ShaderDebugView::FullRender.index(), 0);
        assert_eq!(ShaderDebugView::IsolateRim.index(), 1);
        assert_eq!(ShaderDebugView::IsolateShadow.index(), 2);

        assert_eq!(
            TurntableState::Paused.toggle_play(),
            TurntableState::Playing10x
        );
        assert_eq!(
            TurntableState::Playing05x.toggle_play(),
            TurntableState::Paused
        );
        assert_eq!(
            TurntableState::Playing10x.toggle_play(),
            TurntableState::Paused
        );
        assert!((TurntableState::Paused.angular_velocity_rad_s() - 0.0).abs() < f32::EPSILON);
        assert!((TurntableState::Playing05x.angular_velocity_rad_s() - 0.4).abs() < f32::EPSILON);
        assert!((TurntableState::Playing10x.angular_velocity_rad_s() - 0.8).abs() < f32::EPSILON);

        let shell = RailShellState::default();
        assert_eq!(shell.route, StudioRoute::LiveStudio);
        assert!(!shell.virtual_camera_enabled);
        assert!(!shell.inspector_collapsed);
        assert_eq!(shell.theme_mode, ThemeMode::SolarizedDark);
        assert_eq!(shell.pip_anchor_corner, PipAnchorCorner::BottomRight);
        assert_eq!(shell.shader_debug_view, ShaderDebugView::FullRender);
        assert_eq!(shell.turntable, TurntableState::Paused);
        assert_ne!(StagingAction::DiscardDraft, StagingAction::CommitToLive);
    }
}
