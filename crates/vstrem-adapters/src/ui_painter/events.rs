//! Interactive UI events and borrowed frame context for the stateless `egui` painter.

use vstrem_i18n::I18nKey;
use vstrem_tokens::LabColor;
use vstrem_ui_layout::{LayoutNode, SolvedLayout, WidgetId};
use vstrem_ui_theme::StyledTree;

use vstrem_i18n::FluentLocalizer;

/// Optional GPU textures rendered by [`crate::VrmRenderer`] for Studio `StageViewportSlot` and `LivePiP`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewportTextures {
    /// Main stage texture (`live` on `LiveStudio`, `staged` on staging views).
    pub main: Option<egui::TextureId>,
    /// Live `DMA-BUF` `PiP` monitor texture (always `live`).
    pub live_pip: Option<egui::TextureId>,
}

/// Borrowed frame inputs for [`super::paint_styled_tree`] and [`super::paint_styled_region`].
pub struct PaintFrame<'a> {
    /// Declarative layout tree.
    pub root: &'a LayoutNode,
    /// Solved `taffy` bounding boxes.
    pub solved: &'a SolvedLayout,
    /// Resolved `vstrem-ui-theme` styles.
    pub styled: &'a StyledTree,
    /// Fluent i18n localizer.
    pub localizer: &'a FluentLocalizer,
    /// Optional `VrmRenderer` textures for Studio live/staged viewports.
    pub viewport_textures: ViewportTextures,
}

/// Interactive UI event captured during clicks, drags, or scroll-wheel hover.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UiInteractionEvent {
    /// Control was clicked.
    Clicked(WidgetId, I18nKey),
    /// Control received a vertical mouse-wheel scroll delta while hovered.
    Scrolled(WidgetId, I18nKey, f32),
    /// CIELAB radial color picker updated the staged color.
    ColorPicked(WidgetId, LabColor),
}
