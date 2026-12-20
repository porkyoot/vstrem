//! Interactive UI events and borrowed frame context for the stateless `egui` painter.

use std::collections::BTreeMap;

use vstrem_i18n::{FluentLocalizer, I18nKey};
use vstrem_tokens::LabColor;
use vstrem_ui_layout::{LayoutNode, SolvedLayout, TuiLogFilterLevel, WidgetId};
use vstrem_ui_theme::StyledTree;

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
    /// Optional per-switch spring thumb progress (`0.0 = OFF`, `1.0 = ON`) from pure state.
    pub switch_progress: Option<&'a BTreeMap<WidgetId, f32>>,
}

/// Interactive UI event captured during hover, press, click, drag, or scroll-wheel.
#[derive(Debug, Clone, PartialEq)]
pub enum UiInteractionEvent {
    /// Pointer is hovering over this widget.
    Hovered(WidgetId),
    /// Primary pointer button is held down on this widget.
    PointerDown(WidgetId),
    /// Primary pointer button was released from this widget.
    PointerUp(WidgetId),
    /// Control was clicked.
    Clicked(WidgetId, I18nKey),
    /// Slider track was dragged or clicked directly to a normalized `[0.0, 1.0]` value.
    SliderDragged(WidgetId, I18nKey, f32),
    /// Control received a vertical mouse-wheel scroll delta or `[-]`/`[+]` stepper click.
    Scrolled(WidgetId, I18nKey, f32),
    /// Discrete notched slider selected a detent index.
    NotchSelected(WidgetId, usize),
    /// 2D orbital trackball sphere dragged by `(d_azimuth_rad, d_elevation_rad)`.
    OrbitalDragged(WidgetId, f32, f32),
    /// CIELAB radial color picker updated the staged color.
    ColorPicked(WidgetId, LabColor),
    /// Spring curve editor handles dragged to `(stiffness, damping_ratio)`.
    SpringDragged(WidgetId, f32, f32),
    /// TUI terminal log filter chip clicked.
    TuiFilterSelected(WidgetId, TuiLogFilterLevel),
    /// TUI terminal search query updated.
    TuiSearchChanged(WidgetId, String),
}

/// Traverses a [`LayoutNode`] tree recursively and returns the first match from `pick`.
pub(super) fn find_layout_node<'a, T>(
    node: &'a LayoutNode,
    pick: &impl Fn(&'a LayoutNode) -> Option<T>,
) -> Option<T> {
    if let Some(found) = pick(node) {
        return Some(found);
    }
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_layout_node(c, pick))
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_layout_node(c, pick))
        }
        _ => None,
    }
}

#[cfg(test)]
pub(super) fn run_headless_paint(
    node: &LayoutNode,
    mut draw: impl FnMut(&egui::Painter, &PaintFrame<'_>),
) -> Result<Vec<egui::Shape>, Box<dyn std::error::Error>> {
    let p = vstrem_tokens::PaletteTokens::embedded()?;
    let d = vstrem_tokens::M3eDimensions::embedded()?;
    let solved = vstrem_ui_layout::solve_layout(node, &d, 800, 600)?;
    let theme =
        vstrem_ui_theme::ResolvedTheme::resolve(vstrem_domain::ThemeMode::SolarizedDark, &p, &d);
    let styled = vstrem_ui_theme::StyledTree::from_layout(node, theme, &d);
    let loc = vstrem_i18n::FluentLocalizer::load(vstrem_i18n::UiLocale::EnUs);
    let frame = PaintFrame {
        root: node,
        solved: &solved,
        styled: &styled,
        localizer: &loc,
        viewport_textures: ViewportTextures::default(),
        switch_progress: None,
    };
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| draw(ui.painter(), &frame));
    out.textures_delta.clear();
    Ok(out.shapes.into_iter().map(|s| s.shape).collect())
}

#[cfg(test)]
mod tests {
    use super::run_headless_paint;

    #[test]
    fn headless_paint_captures_emitted_shapes() -> Result<(), Box<dyn std::error::Error>> {
        let node = vstrem_ui_layout::LayoutNode::Container {
            id: vstrem_ui_layout::WidgetId(1),
            direction: vstrem_ui_layout::StackDirection::Column,
            surface: vstrem_ui_layout::SurfaceRole::Canvas,
            children: Vec::new(),
        };
        let shapes = run_headless_paint(&node, |painter, frame| {
            assert!(frame.solved.root_size.0 > 0.0 && frame.solved.root_size.1 > 0.0);
            painter.circle_filled(egui::Pos2::new(10.0, 10.0), 4.0, egui::Color32::WHITE);
        })?;
        assert_eq!(shapes.len(), 1);
        Ok(())
    }
}
