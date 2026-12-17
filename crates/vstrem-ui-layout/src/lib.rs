//! Plane 2 (`Mise en page`) pure `taffy` layout algebra and WCAG 2.2 `accesskit` descriptors.

mod a11y;
mod atoms;
mod molecules;
mod organisms;
mod roles;
mod taffy_solve;
mod taffy_specs;
mod tree;

pub use a11y::build_accesskit_tree;
pub use atoms::{
    ComparatorButton, DecoratorButton, IconButton, RoundedMediaThumbnail, TelemetryBadge,
    UnambiguousSwitch,
};
pub use molecules::{
    ExpressionDetectEditTile, NotchSpec, SegmentedGroupMolecule, SegmentedItem, SliderKind,
    SliderMolecule, StagingCommitBar,
};
pub use organisms::{
    CielabRadialColorPicker, FloatingToolbar, LivePiPMonitorFrame, OrbitalDirectionSphere,
    SpringSpeedCurveEditor, StudioNavRail,
};
pub use roles::{
    ControlBounds, DecoratorButtonVariant, IconGlyph, InteractionState, MediaAspect,
    SegmentedGroupKind, SegmentedSeparator, SurfaceRole, WidgetId,
};
pub use taffy_solve::solve_layout;
pub use taffy_specs::SolvedLayout;
pub use tree::{LayoutError, LayoutNode, StackDirection, TonalInspectorCard};
