//! Generic stateless painter projecting `StyledTree` + `SolvedLayout` into `egui` & SDF quads.

use egui::{Rect, Ui};
use vstrem_ui_layout as layout;

use super::box_painter;
use super::events::PaintFrame;

fn bounds_to_rect(b: &layout::ControlBounds, origin: egui::Pos2) -> Rect {
    Rect::from_min_size(
        egui::Pos2::new(origin.x + b.x, origin.y + b.y),
        egui::Vec2::new(b.width, b.height),
    )
}

fn find_sdf_kind(
    node: &layout::LayoutNode,
    target: layout::WidgetId,
) -> Option<super::sdf_shaders::SdfShaderKind> {
    match node {
        layout::LayoutNode::Container { children, .. }
        | layout::LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_sdf_kind(c, target))
        }
        layout::LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_sdf_kind(c, target))
        }
        layout::LayoutNode::CielabRadialColorPicker(p) if p.id == target => {
            Some(super::sdf_shaders::SdfShaderKind::CielabRadialPicker)
        }
        layout::LayoutNode::OrbitalDirectionSphere(o) if o.id == target => {
            Some(super::sdf_shaders::SdfShaderKind::OrbitalDirectionSphere)
        }
        layout::LayoutNode::SpringSpeedCurveEditor(c) if c.id == target => {
            Some(super::sdf_shaders::SdfShaderKind::SpringSpeedCurve)
        }
        _ => None,
    }
}

fn paint_surfaces(painter: &egui::Painter, origin: egui::Pos2, frame: &PaintFrame<'_>) {
    let palette = &frame.styled.theme.palette;
    let outline = box_painter::to_color32(
        vstrem_ui_theme::ThemeColor::from_lab(palette.outline_variant),
        0.8,
    );
    for surf in &frame.solved.surfaces {
        let rect = Rect::from_min_size(
            egui::Pos2::new(origin.x + surf.x, origin.y + surf.y),
            egui::Vec2::new(surf.width, surf.height),
        );
        let Some(style) = frame.styled.styles.get(&surf.id) else {
            continue;
        };
        let r = egui::CornerRadius::same(20);
        painter.rect(
            rect,
            r,
            box_painter::to_color32(style.background, style.opacity),
            egui::Stroke::new(1.0, outline),
            egui::StrokeKind::Inside,
        );
    }
}

fn paint_control(
    painter: &egui::Painter,
    rect: Rect,
    ctrl: &layout::ControlBounds,
    frame: &PaintFrame<'_>,
) {
    if let Some(kind) = find_sdf_kind(frame.root, ctrl.id) {
        painter.add(super::sdf_callback::SdfPaintCallback { kind }.into_paint_callback(rect));
    } else if super::atom_painter::try_paint_atom(painter, rect, ctrl.id, frame)
        || super::molecule_painter::try_paint_molecule(painter, rect, ctrl.id, frame)
        || super::organism_painter::try_paint_organism(painter, rect, ctrl.id, frame)
    {
        tracing::trace!(id = ctrl.id.0, "painted_expressive_widget");
    } else if let Some(style) = frame.styled.styles.get(&ctrl.id) {
        box_painter::draw_styled_box(painter, rect, style, frame.localizer.get(ctrl.label));
        let ctx = box_painter::GhostDrawCtx {
            node: frame.root,
            target: ctrl.id,
            styled: frame.styled,
        };
        box_painter::maybe_draw_ghost_wave(painter, rect, &ctx);
    }
}

fn interact_standard_control(
    ui: &Ui,
    rect: Rect,
    ctrl: &layout::ControlBounds,
    scroll_y: f32,
) -> Option<super::events::UiInteractionEvent> {
    let resp = ui.interact(
        rect,
        ui.make_persistent_id(egui::IdSalt::new(ctrl.id.0)),
        egui::Sense::click(),
    );
    if resp.clicked() {
        return Some(super::events::UiInteractionEvent::Clicked(
            ctrl.id, ctrl.label,
        ));
    }
    if resp.hovered() && scroll_y.abs() > 0.1 {
        return Some(super::events::UiInteractionEvent::Scrolled(
            ctrl.id,
            scroll_y * 0.002,
        ));
    }
    None
}

/// Paints a solved `LayoutNode` tree into an arbitrary `ui` region at `origin` and returns captured events.
pub fn paint_styled_region(
    ui: &mut Ui,
    origin: egui::Pos2,
    frame: &PaintFrame<'_>,
) -> Vec<super::events::UiInteractionEvent> {
    let mut events = Vec::new();
    let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
    paint_surfaces(ui.painter(), origin, frame);
    for ctrl in &frame.solved.controls {
        let rect = bounds_to_rect(ctrl, origin);
        if let Some(colors) = super::cielab_geom::find_picker_colors(frame.root, ctrl.id) {
            if let Some(ev) =
                super::cielab_picker::paint_cielab_picker(ui, rect, colors, frame.styled)
            {
                events.push(ev);
            }
            continue;
        }
        if let Some(ev) = interact_standard_control(ui, rect, ctrl, scroll_y) {
            events.push(ev);
        }
        paint_control(ui.painter(), rect, ctrl, frame);
    }
    events
}

/// Paints a solved `LayoutNode` tree and its `StyledTree` onto `ui`.
pub fn paint_styled_tree(ui: &mut Ui, frame: &PaintFrame<'_>) {
    let canvas_bg = box_painter::to_color32(frame.styled.canvas_color(), 1.0);
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(canvas_bg))
        .show(ui, |ui| {
            let captured = paint_styled_region(ui, egui::Pos2::ZERO, frame);
            tracing::trace!(events = captured.len(), "painted_styled_tree");
        });
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{PaintFrame, layout, paint_styled_tree};
    use crate::ui_painter::fluent::{FluentLocalizer, UiLocale};

    #[test]
    fn paints_styled_tree_headlessly_in_egui_context() -> Result<(), Box<dyn std::error::Error>> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let node = layout::LayoutNode::IconButton(layout::IconButton {
            id: layout::WidgetId(1),
            label: vstrem_domain::I18nKey::ShellThemeToggle,
            icon: layout::IconGlyph::ThemeMode,
            state: layout::InteractionState::VrFocused,
        });
        let solved = layout::solve_layout(&node, &dims, 1280, 720)?;
        let theme = vstrem_ui_theme::ResolvedTheme::resolve(
            vstrem_domain::ThemeMode::SolarizedDark,
            &palettes,
            &dims,
        );
        let styled = vstrem_ui_theme::StyledTree::from_layout(&node, theme, &dims);
        let localizer = FluentLocalizer::load(UiLocale::FrFr);

        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let frame = PaintFrame {
                root: &node,
                solved: &solved,
                styled: &styled,
                localizer: &localizer,
            };
            paint_styled_tree(ui, &frame);
        });
        assert_ne!(output.shapes.len(), 0);
        output.textures_delta.clear();
        Ok(())
    }
}
