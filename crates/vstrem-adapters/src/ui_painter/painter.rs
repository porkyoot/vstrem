//! Generic stateless painter projecting `StyledTree` + `SolvedLayout` into `egui` & SDF quads.

use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2};
use vstrem_ui_layout::{ControlBounds, LayoutNode, SolvedLayout, WidgetId};
use vstrem_ui_theme::{ResolvedWidgetStyle, StyledTree, ThemeColor};

use super::fluent::FluentLocalizer;
use super::sdf_callback::SdfPaintCallback;
use super::sdf_shaders::{SdfShaderKind, SdfUniforms};

/// Borrowed frame inputs for [`paint_styled_tree`].
pub struct PaintFrame<'a> {
    /// Declarative layout tree.
    pub root: &'a LayoutNode,
    /// Solved `taffy` bounding boxes.
    pub solved: &'a SolvedLayout,
    /// Resolved `vstrem-ui-theme` styles.
    pub styled: &'a StyledTree,
    /// Fluent i18n localizer.
    pub localizer: &'a FluentLocalizer,
}

fn f32_to_u8(val: f32) -> u8 {
    let clamped = val.clamp(0.0, 255.0);
    (0_u8..=255)
        .find(|&b| f32::from(b) >= clamped - 0.5)
        .unwrap_or(255)
}

fn to_color32(color: ThemeColor, opacity: f32) -> Color32 {
    let a = f32_to_u8(opacity.clamp(0.0, 1.0) * 255.0);
    let [r, g, b, alpha] = color.to_srgba8(a);
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

fn bounds_to_rect(b: &ControlBounds) -> Rect {
    Rect::from_min_size(Pos2::new(b.x, b.y), Vec2::new(b.width, b.height))
}

fn draw_styled_box(painter: &egui::Painter, rect: Rect, style: &ResolvedWidgetStyle, label: &str) {
    let radius_u8 = f32_to_u8(style.corner_radius_px);
    let rounding = CornerRadius::same(radius_u8);
    let fill = to_color32(style.background, style.opacity);
    let stroke = style.border.map_or(Stroke::NONE, |b| {
        Stroke::new(1.0, to_color32(b, style.opacity))
    });
    painter.rect(rect, rounding, fill, stroke, StrokeKind::Inside);

    if let Some(halo) = style.focus_halo {
        let halo_rect = rect.expand(halo.width_px);
        painter.rect_stroke(
            halo_rect,
            rounding,
            Stroke::new(halo.width_px, to_color32(halo.color, 1.0)),
            StrokeKind::Outside,
        );
    }

    let font_id = if (style.font_axis.mono - 1.0).abs() < 0.1 {
        egui::FontId::monospace(14.0)
    } else {
        egui::FontId::proportional(15.0)
    };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_id,
        to_color32(style.foreground, style.opacity),
    );
}

fn find_sdf_kind(node: &LayoutNode, target: WidgetId) -> Option<SdfShaderKind> {
    match node {
        LayoutNode::Container { children, .. } => {
            children.iter().find_map(|c| find_sdf_kind(c, target))
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_sdf_kind(c, target))
        }
        LayoutNode::CielabRadialColorPicker(p) if p.id == target => {
            Some(SdfShaderKind::CielabRadialPicker)
        }
        LayoutNode::OrbitalDirectionSphere(o) if o.id == target => {
            Some(SdfShaderKind::OrbitalDirectionSphere)
        }
        LayoutNode::SpringSpeedCurveEditor(c) if c.id == target => {
            Some(SdfShaderKind::SpringSpeedCurve)
        }
        _ => None,
    }
}

fn build_sdf_uniforms(kind: SdfShaderKind, styled: &StyledTree) -> SdfUniforms {
    let s = &styled.theme.surfaces;
    let primary = ThemeColor::from_lab(styled.theme.palette.primary);
    let kind_f32 = match kind {
        SdfShaderKind::AlphaCheckerboard => 0.0,
        SdfShaderKind::CielabRadialPicker => 1.0,
        SdfShaderKind::OrbitalDirectionSphere => 2.0,
        SdfShaderKind::SpringSpeedCurve => 3.0,
    };
    SdfUniforms {
        color_a: s.checker_a.to_linear_rgba(1.0),
        color_b: s.checker_b.to_linear_rgba(1.0),
        accent: primary.to_linear_rgba(1.0),
        params: [16.0, 0.76, 0.0, kind_f32],
    }
}

/// Paints a solved `LayoutNode` tree and its `StyledTree` onto `ui`.
pub fn paint_styled_tree(ui: &mut Ui, frame: &PaintFrame<'_>) {
    let canvas_bg = to_color32(frame.styled.canvas_color(), 1.0);
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(canvas_bg))
        .show(ui, |ui| {
            let painter = ui.painter();
            for ctrl in &frame.solved.controls {
                let rect = bounds_to_rect(ctrl);
                if let Some(kind) = find_sdf_kind(frame.root, ctrl.id) {
                    let uniforms = build_sdf_uniforms(kind, frame.styled);
                    painter.add(SdfPaintCallback { uniforms }.into_paint_callback(rect));
                } else if let Some(style) = frame.styled.styles.get(&ctrl.id) {
                    let label = frame.localizer.get(ctrl.label);
                    draw_styled_box(painter, rect, style, label);
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use egui::Context;
    use vstrem_domain::{I18nKey, ThemeMode};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{
        IconButton, IconGlyph, InteractionState, LayoutNode, WidgetId, solve_layout,
    };
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::{PaintFrame, paint_styled_tree};
    use crate::ui_painter::fluent::{FluentLocalizer, UiLocale};

    #[test]
    fn paints_styled_tree_headlessly_in_egui_context() -> Result<(), Box<dyn std::error::Error>> {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let node = LayoutNode::IconButton(IconButton {
            id: WidgetId(1),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: InteractionState::VrFocused,
        });
        let solved = solve_layout(&node, &dims, 1280, 720)?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &palettes, &dims);
        let styled = StyledTree::from_layout(&node, theme, &dims);
        let localizer = FluentLocalizer::load(UiLocale::FrFr);

        let ctx = Context::default();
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
