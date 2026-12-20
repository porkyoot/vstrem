//! Interactive Material Design 3 Expressive CIELAB radial color picker painter.

use egui::{Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use vstrem_tokens::LabColor;
use vstrem_ui_theme::{StyledTree, ThemeColor};

use super::cielab_geom::{PickerColors, ab_to_disc_pos, handle_disc_input, l_star_to_ring_pos};
use super::cielab_swatch::paint_swatch_and_readout;
use super::events::UiInteractionEvent;
use super::sdf_callback::SdfPaintCallback;
use super::sdf_shaders::SdfShaderKind;

fn c32(color: ThemeColor, alpha: u8) -> Color32 {
    let [r, g, b, a] = color.to_srgba8(alpha);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn lab_c32(lab: LabColor) -> Color32 {
    c32(ThemeColor::from_lab(lab), 255)
}

fn paint_reticles(painter: &egui::Painter, disc_rect: Rect, staged: LabColor, styled: &StyledTree) {
    let p = &styled.theme.palette;
    let center = disc_rect.center();
    let half = disc_rect.width().min(disc_rect.height()) * 0.5;
    let ring_pos = l_star_to_ring_pos(center, half, staged.l());
    let l_gray = LabColor::new(staged.l(), 0.0, 0.0).unwrap_or(staged);
    let stroke = Stroke::new(2.5, c32(ThemeColor::from_lab(p.on_surface), 255));
    painter.circle(ring_pos, 10.0, lab_c32(l_gray), stroke);

    let ab_pos = ab_to_disc_pos(center, half, staged);
    painter.circle(ab_pos, 9.0, lab_c32(staged), stroke);
    painter.circle_stroke(
        ab_pos,
        6.5,
        Stroke::new(1.5, c32(ThemeColor::from_lab(p.surface), 230)),
    );
}

fn paint_card_chrome(ui: &Ui, rect: Rect, compact: bool, styled: &StyledTree) {
    if !compact {
        ui.painter().rect(
            rect,
            CornerRadius::same(24),
            c32(styled.theme.surfaces.level2_card, 255),
            Stroke::new(
                1.0,
                c32(
                    ThemeColor::from_lab(styled.theme.palette.outline_variant),
                    255,
                ),
            ),
            StrokeKind::Inside,
        );
    }
}

/// Paints the M3 Expressive CIELAB radial color picker card (`Compact` or `Full`) and handles drag & scroll.
pub fn paint_cielab_picker(
    ui: &Ui,
    rect: Rect,
    colors: PickerColors,
    styled: &StyledTree,
) -> Option<UiInteractionEvent> {
    let compact = rect.height() < 180.0 || rect.width() < 180.0;
    paint_card_chrome(ui, rect, compact, styled);
    let footer_h = if compact { 8.0 } else { 86.0 };
    let pad = if compact { 4.0_f32 } else { 14.0_f32 };
    let disc_side = pad
        .mul_add(-2.0, rect.width())
        .min(rect.height() - footer_h)
        .max(64.0);
    let disc_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, disc_side.mul_add(0.5, rect.min.y + pad)),
        Vec2::splat(disc_side),
    );
    let resp = ui.interact(
        disc_rect,
        ui.make_persistent_id(egui::IdSalt::new((colors.id.0, "cielab_disc"))),
        Sense::click_and_drag(),
    );
    if resp.hovered() {
        let primary = c32(ThemeColor::from_lab(styled.theme.palette.primary), 255);
        ui.painter().rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(24),
            Stroke::new(2.0, primary),
            StrokeKind::Outside,
        );
    }
    ui.painter().add(
        SdfPaintCallback {
            kind: SdfShaderKind::CielabRadialPicker,
        }
        .into_paint_callback(disc_rect),
    );
    paint_reticles(ui.painter(), disc_rect, colors.staged, styled);
    let input_ev = handle_disc_input(ui, &resp, disc_rect, colors);
    if compact {
        input_ev
    } else {
        input_ev.or_else(|| paint_swatch_and_readout(ui, rect, colors, styled))
    }
}

#[cfg(test)]
mod tests {
    use egui::{Context, Event, PointerButton, Pos2, RawInput, Rect, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{CielabRadialColorPicker, InteractionState, LayoutNode, WidgetId};
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::{PickerColors, paint_cielab_picker};

    fn step_picker(
        ctx: &Context,
        colors: PickerColors,
        styled: &StyledTree,
        events: Vec<Event>,
    ) -> Option<crate::ui_painter::events::UiInteractionEvent> {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(252.0, 308.0));
        let mut emitted = None;
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(rect),
                events,
                ..RawInput::default()
            },
            |ui| emitted = paint_cielab_picker(ui, rect, colors, styled),
        );
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        emitted
    }

    fn pointer_btn(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn paints_and_emits_color_picked_on_disc_click() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let picker = LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
            id: WidgetId(3102),
            live_color: theme.palette.primary,
            staged_color: theme.palette.tertiary,
            state: InteractionState::Resting,
        });
        let styled = StyledTree::from_layout(&picker, theme.clone(), &d);
        let colors = PickerColors {
            id: WidgetId(3102),
            live: theme.palette.primary,
            staged: theme.palette.tertiary,
        };
        let ctx = Context::default();
        let pos = Pos2::new(126.0, 126.0);
        let _ = step_picker(&ctx, colors, &styled, Vec::new());
        let _ = step_picker(
            &ctx,
            colors,
            &styled,
            vec![Event::PointerMoved(pos), pointer_btn(pos, true)],
        );
        let emitted = step_picker(&ctx, colors, &styled, vec![pointer_btn(pos, false)]);
        assert!(matches!(
            emitted,
            Some(crate::ui_painter::events::UiInteractionEvent::ColorPicked(WidgetId(3102), lab))
                if (lab.l() - theme.palette.tertiary.l()).abs() < 1e-4 && lab.a().abs() < 1e-4
        ));
        Ok(())
    }
}
