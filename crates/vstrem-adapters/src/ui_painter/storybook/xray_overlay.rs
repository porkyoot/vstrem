//! X-Ray Layout visual overlay rendering `taffy` boxes, `8/16/24px` spacing, and `< 56px` error frames.

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_layout::SolvedLayout;
use vstrem_ui_layout::storybook::XRayAuditReport;
use vstrem_ui_theme::{StyledTree, ThemeColor};

/// Borrowed inputs for [`paint_xray_overlay`].
pub struct XRayOverlayInput<'a> {
    /// Top-left stage origin in screen coordinates.
    pub origin: Pos2,
    /// Solved `taffy` bounding boxes.
    pub solved: &'a SolvedLayout,
    /// X-Ray geometric audit report.
    pub report: &'a XRayAuditReport,
    /// Resolved theme styles.
    pub styled: &'a StyledTree,
}

fn color32(color: ThemeColor, alpha: u8) -> Color32 {
    let [r, g, b, a] = color.to_srgba8(alpha);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Paints `taffy` bounding boxes, `8/16/24px` spacing guides, and red `< 56px` / collision frames.
pub fn paint_xray_overlay(painter: &egui::Painter, input: &XRayOverlayInput<'_>) {
    let p = &input.styled.theme.palette;
    let ok_color = color32(ThemeColor::from_lab(p.primary), 220);
    let err_color = color32(ThemeColor::from_lab(p.error), 255);
    let guide_color = color32(ThemeColor::from_lab(p.warning), 230);

    for ctrl in &input.solved.controls {
        let min = Pos2::new(input.origin.x + ctrl.x, input.origin.y + ctrl.y);
        let rect = Rect::from_min_size(min, Vec2::new(ctrl.width, ctrl.height));
        let is_bad = input.report.is_hit_violation(ctrl.id) || input.report.is_colliding(ctrl.id);
        let stroke = if is_bad {
            Stroke::new(2.5, err_color)
        } else {
            Stroke::new(1.0, ok_color)
        };
        painter.rect_stroke(rect, CornerRadius::ZERO, stroke, StrokeKind::Outside);
        let dims_tag = format!("{}x{}", ctrl.width.round(), ctrl.height.round());
        painter.text(
            Pos2::new(rect.min.x + 4.0, rect.min.y + 2.0),
            Align2::LEFT_TOP,
            dims_tag,
            FontId::monospace(11.0),
            if is_bad { err_color } else { guide_color },
        );
    }

    let sp = input.report.spacing;
    let err_count = input.report.hit_target_violations.len() + input.report.collisions.len();
    let summary = format!(
        "X-Ray: {}/{}/{}px | min {}px | err={err_count}",
        sp.friend_tight.round(),
        sp.friend_group.round(),
        sp.section_gap.round(),
        sp.vr_min_hit.round(),
    );
    painter.text(
        Pos2::new(input.origin.x + 4.0, (input.origin.y - 18.0).max(2.0)),
        Align2::LEFT_TOP,
        summary,
        FontId::monospace(12.0),
        if input.report.is_clean() {
            guide_color
        } else {
            err_color
        },
    );
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2};
    use vstrem_domain::ThemeMode;
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::storybook::audit_layout;
    use vstrem_ui_layout::{
        ControlBounds, LayoutNode, SolvedLayout, StackDirection, SurfaceRole, WidgetId,
    };
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::{XRayOverlayInput, paint_xray_overlay};

    #[test]
    fn paints_red_frames_for_sub_56px_controls_headlessly() -> Result<(), Box<dyn std::error::Error>>
    {
        let palettes = PaletteTokens::embedded()?;
        let dims = M3eDimensions::embedded()?;
        let solved = SolvedLayout {
            root_size: (300.0, 120.0),
            controls: vec![ControlBounds {
                id: WidgetId(7),
                x: 8.0,
                y: 8.0,
                width: 40.0,
                height: 40.0,
                min_hit_height: 56.0,
                label: I18nKey::AtomButtonRole,
                z_layer: vstrem_ui_layout::ZLayer::Chrome,
            }],
            surfaces: vec![],
            anatomy: std::collections::BTreeMap::new(),
        };
        let report = audit_layout(&solved, &dims);
        assert!(!report.is_clean());
        let root = LayoutNode::Container {
            id: WidgetId(1),
            direction: StackDirection::Row,
            surface: SurfaceRole::Canvas,
            children: Vec::new(),
        };
        let styled = StyledTree::from_layout(
            &root,
            ResolvedTheme::resolve(ThemeMode::SolarizedDark, &palettes, &dims),
            &dims,
        );
        let ctx = Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let input = XRayOverlayInput {
                origin: Pos2::new(0.0, 24.0),
                solved: &solved,
                report: &report,
                styled: &styled,
            };
            paint_xray_overlay(ui.painter(), &input);
        });
        assert_ne!(output.shapes.len(), 0);
        output.textures_delta.clear();
        Ok(())
    }
}
