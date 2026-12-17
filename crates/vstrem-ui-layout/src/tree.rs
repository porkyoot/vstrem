//! Declarative `LayoutNode` algebra and typed layout errors.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use vstrem_domain::I18nKey;

use super::atoms::{
    AnchoredBadge, ComparatorButton, DecoratorButton, IconButton, MaterialChip,
    RoundedMediaThumbnail, TelemetryBadge, UnambiguousSwitch,
};
use super::icons::MaterialIconNode;
use super::layout_box::BoxLayout;
use super::molecules::{
    ExpressionDetectEditTile, SegmentedGroupMolecule, SliderMolecule, StagingCommitBar,
};
use super::organisms::{
    CielabRadialColorPicker, FloatingToolbar, LivePiPMonitorFrame, OrbitalDirectionSphere,
    SpringSpeedCurveEditor, StageViewportSlot, StudioNavRail,
};
use super::organisms_tui::KittyCompatibleTuiLogTerminal;
use super::roles::{SurfaceRole, WidgetId};
use super::shapes::ShapeCropDecorator;

/// Collapsible tonal inspector card (`24px` radius, compact `320px` or standard `430px`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TonalInspectorCard {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Card header label key.
    pub title: I18nKey,
    /// `true` for compact `320px` width (`LiveStudio`), `false` for standard `430px`.
    pub compact: bool,
    /// Declarative child layout nodes.
    pub children: Vec<LayoutNode>,
}

/// Errors produced by pure layout solving or accessibility tree construction.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LayoutError {
    /// `taffy` layout engine returned an internal error.
    #[error("taffy layout error: {0}")]
    Taffy(String),
    /// Viewport dimensions are not finite and strictly positive.
    #[error("invalid viewport dimensions: {width}x{height}")]
    InvalidViewport {
        /// Viewport width.
        width: u32,
        /// Viewport height.
        height: u32,
    },
    /// Empty container or invalid segment count.
    #[error("invalid layout node configuration: {0}")]
    InvalidNode(&'static str),
}

/// Flex direction for pure layout containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StackDirection {
    /// Horizontal row.
    Row,
    /// Vertical column.
    #[default]
    Column,
}

/// Pure declarative layout node composing Atoms, Molecules, and Organisms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LayoutNode {
    /// Generic flex container using `M3eDimensions` spacing tokens.
    Container {
        /// Stable container identifier.
        id: WidgetId,
        /// Row or Column stack direction.
        direction: StackDirection,
        /// Semantic tonal surface role.
        surface: SurfaceRole,
        /// Ordered child nodes.
        children: Vec<Self>,
    },
    /// Responsive composited container with dynamic padding, margins, gap, and flex wrap.
    Box {
        /// Stable container identifier.
        id: WidgetId,
        /// Row or Column stack direction.
        direction: StackDirection,
        /// Semantic tonal surface role rendered behind children.
        surface: SurfaceRole,
        /// Dynamic padding, margin, gap, and responsive breakpoint options.
        layout: BoxLayout,
        /// Ordered child nodes (can nest arbitrarily).
        children: Vec<Self>,
    },
    /// M3 Expressive Decorator Button atom.
    DecoratorButton(DecoratorButton),
    /// Compact M3 Icon Button atom.
    IconButton(IconButton),
    /// Unambiguous M3 Switch atom.
    UnambiguousSwitch(UnambiguousSwitch),
    /// Threshold comparator operator button atom (`>=` / `<=`).
    ComparatorButton(ComparatorButton),
    /// Rounded media preview thumbnail atom.
    RoundedMediaThumbnail(RoundedMediaThumbnail),
    /// Compact status telemetry badge atom.
    TelemetryBadge(TelemetryBadge),
    /// Authentic Material Design 3 anchored small/large badge on an icon destination.
    AnchoredBadge(AnchoredBadge),
    /// Material Design 3 Expressive Filter / Input / Assist chip atom.
    MaterialChip(MaterialChip),
    /// Material Design 3 Expressive 35-shape crop decorator atom.
    ShapeCrop(ShapeCropDecorator),
    /// Dynamically parameterized Google Material Symbol icon atom.
    MaterialIcon(MaterialIconNode),
    /// Single parametric slider molecule (all 4 variants).
    Slider(SliderMolecule),
    /// Single parametric segmented group molecule.
    SegmentedGroup(SegmentedGroupMolecule),
    /// Dual-signal expression detect & edit tile molecule.
    ExpressionDetectEditTile(ExpressionDetectEditTile),
    /// Safe-Stream Staging commit bar molecule.
    StagingCommitBar(StagingCommitBar),
    /// Far-left M3 Studio Navigation Rail organism.
    StudioNavRail(StudioNavRail),
    /// Elevated `64px` floating toolbar organism.
    FloatingToolbar(FloatingToolbar),
    /// Collapsible tonal inspector card organism.
    TonalInspectorCard(TonalInspectorCard),
    /// Draggable Live Stream `PiP` Monitor organism.
    LivePiPMonitorFrame(LivePiPMonitorFrame),
    /// Orbital XY 3D direction sphere organism.
    OrbitalDirectionSphere(OrbitalDirectionSphere),
    /// Perceptual CIELAB radial color picker organism.
    CielabRadialColorPicker(CielabRadialColorPicker),
    /// M3 Spring & speed curve editor organism.
    SpringSpeedCurveEditor(SpringSpeedCurveEditor),
    /// Center 3D stage viewport slot organism (alpha checkerboard + Cyan ratio brackets + 3D overlay).
    StageViewportSlot(StageViewportSlot),
    /// Full-screen Kitty-compatible TUI & log terminal organism (`screen-14`, zero 3D viewport).
    KittyCompatibleTuiLogTerminal(KittyCompatibleTuiLogTerminal),
}
