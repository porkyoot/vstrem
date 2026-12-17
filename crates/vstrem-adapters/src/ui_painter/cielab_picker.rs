//! Interactive Material Design 3 Expressive CIELAB radial color picker painter.

use egui::{
    Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use vstrem_tokens::LabColor;
use vstrem_ui_theme::{StyledTree, ThemeColor};

use super::cielab_geom::{PickerColors, ab_to_disc_pos, handle_disc_input, l_star_to_ring_pos};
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

fn paint_readout_text(
    painter: &egui::Painter,
    card_rect: Rect,
    staged: LabColor,
    styled: &StyledTree,
) {
    let srgb = staged.to_srgb8();
    let readout = format!(
        "L*{:.0} a*{:.0} b*{:.0}  #{:02X}{:02X}{:02X}",
        staged.l(),
        staged.a(),
        staged.b(),
        srgb.r,
        srgb.g,
        srgb.b
    );
    painter.text(
        Pos2::new(card_rect.center().x, card_rect.max.y - 17.0),
        Align2::CENTER_CENTER,
        readout,
        FontId::monospace(12.0),
        c32(ThemeColor::from_lab(styled.theme.palette.on_surface), 255),
    );
}

fn paint_swatch_and_readout(
    ui: &Ui,
    card_rect: Rect,
    colors: PickerColors,
    styled: &StyledTree,
) -> Option<UiInteractionEvent> {
    let painter = ui.painter();
    let swatch_rect = Rect::from_min_max(
        Pos2::new(card_rect.min.x + 14.0, card_rect.max.y - 62.0),
        Pos2::new(card_rect.max.x - 14.0, card_rect.max.y - 34.0),
    );
    let mid_x = swatch_rect.center().x;
    let live_half = Rect::from_min_max(swatch_rect.min, Pos2::new(mid_x, swatch_rect.max.y));
    let staged_half = Rect::from_min_max(Pos2::new(mid_x, swatch_rect.min.y), swatch_rect.max);
    let left_r = CornerRadius {
        nw: 14,
        sw: 14,
        ne: 2,
        se: 2,
    };
    let right_r = CornerRadius {
        nw: 2,
        sw: 2,
        ne: 14,
        se: 14,
    };
    painter.rect_filled(live_half, left_r, lab_c32(colors.live));
    painter.rect_filled(staged_half, right_r, lab_c32(colors.staged));
    painter.rect_stroke(
        swatch_rect,
        CornerRadius::same(14),
        Stroke::new(
            1.0,
            c32(
                ThemeColor::from_lab(styled.theme.palette.outline_variant),
                255,
            ),
        ),
        StrokeKind::Inside,
    );
    paint_readout_text(painter, card_rect, colors.staged, styled);
    let reset_resp = ui.interact(
        live_half,
        ui.make_persistent_id(egui::IdSalt::new((colors.id.0, "reset_live"))),
        Sense::click(),
    );
    reset_resp
        .clicked()
        .then_some(UiInteractionEvent::ColorPicked(colors.id, colors.live))
}

/// Paints the M3 Expressive CIELAB radial color picker card and handles ring/disc drag & scroll.
pub fn paint_cielab_picker(
    ui: &Ui,
    rect: Rect,
    colors: PickerColors,
    styled: &StyledTree,
) -> Option<UiInteractionEvent> {
    let palette = &styled.theme.palette;
    let surfaces = &styled.theme.surfaces;
    ui.painter().rect(
        rect,
        CornerRadius::same(24),
        c32(surfaces.level2_card, 255),
        Stroke::new(1.0, c32(ThemeColor::from_lab(palette.outline_variant), 255)),
        StrokeKind::Inside,
    );
    let disc_side = (rect.width() - 28.0).min(rect.height() - 82.0).max(80.0);
    let disc_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, disc_side.mul_add(0.5, rect.min.y + 14.0)),
        Vec2::splat(disc_side),
    );
    let resp = ui.interact(
        disc_rect,
        ui.make_persistent_id(egui::IdSalt::new((colors.id.0, "cielab_disc"))),
        Sense::click_and_drag(),
    );
    if resp.hovered() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(24),
            Stroke::new(2.0, c32(ThemeColor::from_lab(palette.primary), 255)),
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
    handle_disc_input(ui, &resp, disc_rect, colors)
        .or_else(|| paint_swatch_and_readout(ui, rect, colors, styled))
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
