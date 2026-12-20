//! Generic stateless painter projecting `StyledTree` + `SolvedLayout` into `egui` & SDF quads.

use egui::Ui;
use vstrem_ui_layout as layout;

use super::box_painter;
use super::events::{PaintFrame, UiInteractionEvent, find_layout_node};
use super::organism_painter;

fn bounds_to_rect(b: &layout::ControlBounds, origin: egui::Pos2) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::Pos2::new(origin.x + b.x, origin.y + b.y),
        egui::Vec2::new(b.width, b.height),
    )
}

fn find_orbital_sphere(
    node: &layout::LayoutNode,
    target: layout::WidgetId,
) -> Option<&layout::OrbitalDirectionSphere> {
    find_layout_node(node, &|n| match n {
        layout::LayoutNode::OrbitalDirectionSphere(o) if o.id == target => Some(o),
        _ => None,
    })
}

fn find_spring_editor(
    node: &layout::LayoutNode,
    target: layout::WidgetId,
) -> Option<&layout::SpringSpeedCurveEditor> {
    find_layout_node(node, &|n| match n {
        layout::LayoutNode::SpringSpeedCurveEditor(s) if s.id == target => Some(s),
        _ => None,
    })
}

fn find_card_title(
    node: &layout::LayoutNode,
    target: layout::WidgetId,
) -> Option<vstrem_i18n::I18nKey> {
    match node {
        layout::LayoutNode::Container { children, .. }
        | layout::LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_card_title(c, target))
        }
        layout::LayoutNode::TonalInspectorCard(card) if card.id == target => Some(card.title),
        layout::LayoutNode::TonalInspectorCard(card) => card
            .children
            .iter()
            .find_map(|c| find_card_title(c, target)),
        _ => None,
    }
}

fn paint_surfaces_for_layer(
    painter: &egui::Painter,
    origin: egui::Pos2,
    frame: &PaintFrame<'_>,
    layer: layout::ZLayer,
) {
    let palette = &frame.styled.theme.palette;
    let outline = box_painter::to_color32(
        vstrem_ui_theme::ThemeColor::from_lab(palette.outline_variant),
        0.8,
    );
    for surf in frame.solved.surfaces.iter().filter(|s| s.z_layer == layer) {
        let rect = egui::Rect::from_min_size(
            egui::Pos2::new(origin.x + surf.x, origin.y + surf.y),
            egui::Vec2::new(surf.width, surf.height),
        );
        let Some(style) = frame.styled.styles.get(&surf.id) else {
            continue;
        };
        let r = egui::CornerRadius::same(24);
        painter.rect(
            rect,
            r,
            box_painter::to_color32(style.background, style.opacity),
            egui::Stroke::new(1.0, outline),
            egui::StrokeKind::Inside,
        );
        if surf.surface == layout::SurfaceRole::FloatingToolbar {
            organism_painter::paint_pod_segment_divider(painter, rect, origin, frame);
        }
        if let Some(title_key) = find_card_title(frame.root, surf.id)
            && !frame.solved.controls.iter().any(|c| {
                c.y >= surf.y && c.y < surf.y + 28.0 && c.x >= surf.x && c.x < surf.x + surf.width
            })
        {
            let ink = box_painter::to_color32(
                vstrem_ui_theme::ThemeColor::from_lab(palette.on_surface),
                1.0,
            );
            painter.text(
                egui::Pos2::new(rect.min.x + 18.0, rect.min.y + 12.0),
                egui::Align2::LEFT_TOP,
                frame.localizer.get(title_key),
                egui::FontId::proportional(15.0),
                ink,
            );
        }
    }
}

fn paint_control(
    painter: &egui::Painter,
    rect: egui::Rect,
    ctrl: &layout::ControlBounds,
    frame: &PaintFrame<'_>,
) {
    if let Some(sphere) = find_orbital_sphere(frame.root, ctrl.id) {
        super::orbital_sphere_painter::paint_orbital_sphere(painter, rect, sphere, frame);
    } else if let Some(editor) = find_spring_editor(frame.root, ctrl.id) {
        super::spring_curve_painter::paint_spring_curve_editor(painter, rect, editor, frame);
    } else if super::atom_painter::try_paint_atom(painter, rect, ctrl.id, frame)
        || super::slider_molecule::paint_slider(painter, rect, ctrl.id, frame)
        || super::molecule_painter::try_paint_molecule(painter, rect, ctrl.id, frame)
        || organism_painter::try_paint_organism(painter, rect, ctrl.id, frame)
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

/// Returns `true` when `pos` falls inside any `ZLayer::Chrome` surface or control,
/// ensuring floating HUD pods and chrome strictly occlude the `ZLayer::StageBackground` 3D stage.
#[must_use]
pub fn is_occluded_by_chrome(
    solved: &layout::SolvedLayout,
    pos: egui::Pos2,
    origin: egui::Pos2,
) -> bool {
    let hit_surface = solved.surfaces.iter().any(|s| {
        s.z_layer == layout::ZLayer::Chrome
            && egui::Rect::from_min_size(
                egui::Pos2::new(origin.x + s.x, origin.y + s.y),
                egui::Vec2::new(s.width, s.height),
            )
            .contains(pos)
    });
    if hit_surface {
        return true;
    }
    solved
        .controls
        .iter()
        .any(|c| c.z_layer == layout::ZLayer::Chrome && bounds_to_rect(c, origin).contains(pos))
}

fn paint_controls_for_layer(
    ui: &Ui,
    origin: egui::Pos2,
    frame: &PaintFrame<'_>,
    layer: layout::ZLayer,
) -> Vec<UiInteractionEvent> {
    let mut events = Vec::new();
    let ptr = ui.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()));
    let chrome_occluded = layer == layout::ZLayer::StageBackground
        && ptr.is_some_and(|p| is_occluded_by_chrome(frame.solved, p, origin));
    for ctrl in frame.solved.controls.iter().filter(|c| c.z_layer == layer) {
        let rect = bounds_to_rect(ctrl, origin);
        if let Some(colors) = super::cielab_geom::find_picker_colors(frame.root, ctrl.id) {
            if let Some(ev) =
                super::cielab_picker::paint_cielab_picker(ui, rect, colors, frame.styled)
            {
                events.push(ev);
            }
            continue;
        }
        if !chrome_occluded {
            events.extend(super::painter_interact::interact_standard_control(
                ui, rect, ctrl, frame,
            ));
        }
        paint_control(ui.painter(), rect, ctrl, frame);
    }
    events
}

/// Paints a solved `LayoutNode` tree into an arbitrary `ui` region at `origin` and returns captured events.
pub fn paint_styled_region(
    ui: &mut Ui,
    origin: egui::Pos2,
    frame: &PaintFrame<'_>,
) -> Vec<UiInteractionEvent> {
    let mut events = Vec::new();
    for layer in [layout::ZLayer::StageBackground, layout::ZLayer::Chrome] {
        paint_surfaces_for_layer(ui.painter(), origin, frame, layer);
        events.extend(paint_controls_for_layer(ui, origin, frame, layer));
    }
    events
}

/// Paints a solved `LayoutNode` tree and its `StyledTree` onto `ui`.
pub fn paint_styled_tree(ui: &mut Ui, frame: &PaintFrame<'_>) {
    let canvas_bg = box_painter::to_color32(frame.styled.canvas_color(), 1.0);
    let canvas_rect = ui.max_rect();
    ui.painter()
        .rect_filled(canvas_rect, egui::CornerRadius::ZERO, canvas_bg);
    let captured = paint_styled_region(ui, canvas_rect.min, frame);
    tracing::trace!(events = captured.len(), "painted_styled_tree");
}

#[cfg(test)]
mod tests {
    use super::paint_styled_tree;

    #[test]
    fn paints_styled_tree_headlessly_in_egui_context() -> Result<(), Box<dyn std::error::Error>> {
        let palettes = vstrem_tokens::PaletteTokens::embedded()?;
        let dims = vstrem_tokens::M3eDimensions::embedded()?;
        let node = vstrem_ui_layout::LayoutNode::IconButton(vstrem_ui_layout::IconButton {
            id: vstrem_ui_layout::WidgetId(1),
            label: vstrem_i18n::I18nKey::ShellThemeToggle,
            icon: vstrem_ui_layout::IconGlyph::ThemeMode,
            state: vstrem_ui_layout::InteractionState::VrFocused,
        });
        let solved = vstrem_ui_layout::solve_layout(&node, &dims, 1280, 720)?;
        let theme = vstrem_ui_theme::ResolvedTheme::resolve(
            vstrem_domain::ThemeMode::SolarizedDark,
            &palettes,
            &dims,
        );
        let styled = vstrem_ui_theme::StyledTree::from_layout(&node, theme, &dims);
        let localizer = vstrem_i18n::FluentLocalizer::load(vstrem_i18n::UiLocale::FrFr);

        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let frame = super::PaintFrame {
                root: &node,
                solved: &solved,
                styled: &styled,
                localizer: &localizer,
                viewport_textures: super::super::events::ViewportTextures::default(),
                switch_progress: None,
            };
            paint_styled_tree(ui, &frame);
        });
        assert_ne!(output.shapes.len(), 0);
        output.textures_delta.clear();
        Ok(())
    }
}
