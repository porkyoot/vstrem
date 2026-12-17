//! Autonomous UI organisms (`StudioNavRail`, `FloatingToolbar`, `TonalInspectorCard`, `LivePiPMonitorFrame`, spatial/color/curve editors).

use serde::{Deserialize, Serialize};
use vstrem_domain::{I18nKey, PipAnchorCorner, RailShellState, SphericalDirection};
use vstrem_tokens::{LabColor, SpringSpec};

use super::atoms::IconButton;
use super::roles::{InteractionState, WidgetId};

/// Far-left persistent M3 Navigation Rail (`88px` width).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StudioNavRail {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Global shell state (active route, virtual camera toggle, inspector collapse, theme).
    pub shell: RailShellState,
}

/// Elevated pill toolbar (`64px` height/thickness) floating over the 3D stage.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FloatingToolbar {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible landmark label key.
    pub label: I18nKey,
    /// `true` for horizontal pill, `false` for vertical edge pill.
    pub horizontal: bool,
    /// Action icon buttons (`>= 56px` hit targets inside a `64px` pill).
    pub items: Vec<IconButton>,
}

/// Draggable Live Stream Picture-in-Picture (`PiP`) Monitor frame (`20px` radius).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LivePiPMonitorFrame {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Docked corner of the stage workspace.
    pub anchor: PipAnchorCorner,
    /// Live broadcast frame rate.
    pub fps: u16,
    /// Whether the live `PipeWire` `DMA-BUF` stream is active.
    pub active: bool,
}

/// Orbital XY 3D Direction Sphere organism with Azimuth/Elevation monospace pills.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OrbitalDirectionSphere {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible role/title label key.
    pub label: I18nKey,
    /// Shared spherical direction `(azimuth_rad, elevation_rad)`.
    pub direction: SphericalDirection,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Perceptual CIELAB Radial Color Picker (outer rotary `L*` ring + inner `a*b*` disc).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CielabRadialColorPicker {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Current live CIELAB color.
    pub live_color: LabColor,
    /// Current staged CIELAB color.
    pub staged_color: LabColor,
    /// Current interaction state.
    pub state: InteractionState,
}

/// M3 Spring & Speed Curve Editor organism (`Base03` grid, Cyan curve, Magenta tangent handles).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringSpeedCurveEditor {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible label key.
    pub label: I18nKey,
    /// Spring-damper parameters from `vstrem-tokens`.
    pub spring: SpringSpec,
    /// Current interaction state.
    pub state: InteractionState,
}
