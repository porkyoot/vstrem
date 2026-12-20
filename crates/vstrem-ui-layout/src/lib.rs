//! Plane 2 (`Mise en page`) pure `taffy` layout algebra and WCAG 2.2 `accesskit` descriptors.

mod a11y;
mod a11y_atoms;
mod atoms;
pub mod icons;
mod layout_box;
mod molecules;
mod organisms;
mod organisms_tui;
pub mod pages;
mod roles;
pub mod shapes;
pub mod storybook;
mod taffy_anatomy;
mod taffy_box;
mod taffy_container;
mod taffy_leaf_style;
mod taffy_measure;
mod taffy_overlay;
mod taffy_slider_anatomy;
mod taffy_solve;
mod taffy_specs;
mod taffy_specs_molecules;
pub mod templates;
mod tree;
mod z_layer;

pub use a11y::build_accesskit_tree;
pub use atoms::{
    AnchoredBadge, ComparatorButton, DecoratorButton, IconButton, LocalizedTemplate, M3BadgeKind,
    M3ChipKind, MaterialChip, RoundedMediaThumbnail, TelemetryBadge, UnambiguousSwitch,
};
pub use icons::{
    MaterialIconNode, MaterialSymbolGrade, MaterialSymbolOpticalSize, MaterialSymbolSpec,
    MaterialSymbolStyle, MaterialSymbolWeight, glyph_to_material_name, material_name_to_glyph,
    rasterize_svg_alpha,
};
pub use layout_box::{BoxLayout, EdgeInsets, ResolvedBoxSpacing, ResponsiveBreakpoint};
pub use molecules::{
    ExpressionDetectEditTile, NotchSpec, SegmentedGroupMolecule, SegmentedItem, SliderKind,
    SliderMolecule, StagingCommitBar,
};
pub use organisms::{
    CielabPickerVariant, CielabRadialColorPicker, FloatingToolbar, LivePiPMonitorFrame,
    OrbitalDirectionSphere, OrbitalSphereVariant, SpringSpeedCurveEditor, StageOverlayMode,
    StageViewportSlot, StudioNavRail,
};
pub use organisms_tui::{KittyCompatibleTuiLogTerminal, TuiLogEntry, TuiLogFilterLevel};
pub use roles::{
    ControlBounds, DecoratorButtonVariant, IconGlyph, InteractionState, MediaAspect,
    SegmentedGroupKind, SegmentedSeparator, SurfaceRole, WidgetId,
};
pub use shapes::{MaterialShape, ShapeCropDecorator, sample_material_shape, shape_contains_point};
pub use taffy_solve::solve_layout;
pub use taffy_specs::{SolvedLayout, SurfaceBounds};
pub use tree::{LayoutError, LayoutNode, StackDirection, TonalInspectorCard};
pub use z_layer::{OverlayAnchor, ZLayer};
