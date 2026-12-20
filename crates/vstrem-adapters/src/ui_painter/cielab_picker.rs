//! Interactive Material Design 3 Expressive CIELAB radial color picker painter.

use vstrem_tokens::LabColor;
use vstrem_ui_layout::CielabPickerVariant;
use vstrem_ui_theme::{StyledTree, ThemeColor};

use super::cielab_geom::{PickerColors, ab_to_disc_pos, handle_disc_input, l_star_to_ring_pos};
use super::cielab_swatch::{SwatchSpec, paint_swatch_and_readout};
use super::color_bridge;
use super::events::UiInteractionEvent;
use super::sdf_callback::SdfPaintCallback;
use super::sdf_shaders::SdfShaderKind;

#[derive(Clone, Copy)]
struct ReticleMetrics {
    ring_r: f32,
    ab_r: f32,
    inner_r: f32,
    stroke_w: f32,
}

impl ReticleMetrics {
    const fn for_mode(compact: bool) -> Self {
        if compact {
            Self {
                ring_r: 5.5,
                ab_r: 4.0,
                inner_r: 2.5,
                stroke_w: 1.5,
            }
        } else {
            Self {
                ring_r: 9.5,
                ab_r: 8.5,
                inner_r: 6.0,
                stroke_w: 2.5,
            }
        }
    }
}

fn c32(color: ThemeColor, alpha: u8) -> egui::Color32 {
    color_bridge::theme_color32_alpha(color, alpha)
}

fn lab_c32(lab: LabColor) -> egui::Color32 {
    color_bridge::lab_color32(lab)
}

fn paint_reticles(
    painter: &egui::Painter,
    disc_rect: egui::Rect,
    colors: PickerColors,
    styled: &StyledTree,
) {
    let p = &styled.theme.palette;
    let center = disc_rect.center();
    let half = disc_rect.width().min(disc_rect.height()) * 0.5;
    let compact = colors.variant == CielabPickerVariant::Compact || disc_rect.width() < 120.0;
    let m = ReticleMetrics::for_mode(compact);
    let ring_pos = l_star_to_ring_pos(center, half, colors.staged.l());
    let l_gray = LabColor::new(colors.staged.l(), 0.0, 0.0).unwrap_or(colors.staged);
    let stroke = egui::Stroke::new(m.stroke_w, c32(ThemeColor::from_lab(p.on_surface), 255));
    painter.circle(ring_pos, m.ring_r, lab_c32(l_gray), stroke);

    let ab_pos = ab_to_disc_pos(center, half, colors.staged);
    painter.circle(ab_pos, m.ab_r, lab_c32(colors.staged), stroke);
    painter.circle_stroke(
        ab_pos,
        m.inner_r,
        egui::Stroke::new(1.0, c32(ThemeColor::from_lab(p.surface), 230)),
    );
}

fn compute_disc_rect(rect: egui::Rect, compact: bool) -> egui::Rect {
    if compact {
        let side = rect.width().min(rect.height());
        egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(side))
    } else {
        let pad = 14.0_f32;
        let disc_side = pad
            .mul_add(-2.0, rect.width())
            .min(rect.height() - 86.0)
            .max(64.0);
        egui::Rect::from_center_size(
            egui::Pos2::new(rect.center().x, disc_side.mul_add(0.5, rect.min.y + pad)),
            egui::Vec2::splat(disc_side),
        )
    }
}

fn paint_card_chrome(
    painter: &egui::Painter,
    rect: egui::Rect,
    compact: bool,
    styled: &StyledTree,
) {
    if !compact {
        painter.rect(
            rect,
            egui::CornerRadius::same(24),
            c32(styled.theme.surfaces.level2_card, 255),
            egui::Stroke::new(
                1.0,
                c32(
                    ThemeColor::from_lab(styled.theme.palette.outline_variant),
                    255,
                ),
            ),
            egui::StrokeKind::Inside,
        );
    }
}

/// Paints the M3 Expressive CIELAB radial color picker card (`Compact` or `Full`) and handles drag & scroll.
pub fn paint_cielab_picker(
    ui: &egui::Ui,
    rect: egui::Rect,
    colors: PickerColors,
    styled: &StyledTree,
) -> Option<UiInteractionEvent> {
    let compact = colors.variant == CielabPickerVariant::Compact
        || rect.height() < 140.0
        || rect.width() < 140.0;
    let painter = ui.painter().with_clip_rect(rect.expand(4.0));
    paint_card_chrome(&painter, rect, compact, styled);
    let disc_rect = compute_disc_rect(rect, compact);
    let resp = ui.interact(
        disc_rect,
        ui.make_persistent_id(egui::IdSalt::new((colors.id.0, "cielab_disc"))),
        egui::Sense::click_and_drag(),
    );
    if resp.hovered() {
        let primary = c32(ThemeColor::from_lab(styled.theme.palette.primary), 255);
        let radius = if compact { 40 } else { 24 };
        painter.rect_stroke(
            rect.expand(2.0),
            egui::CornerRadius::same(radius),
            egui::Stroke::new(2.0, primary),
            egui::StrokeKind::Outside,
        );
    }
    painter.add(
        SdfPaintCallback::for_widget(SdfShaderKind::CielabRadialPicker, colors.id)
            .into_paint_callback(disc_rect),
    );
    paint_reticles(&painter, disc_rect, colors, styled);
    let input_ev = handle_disc_input(ui, &resp, disc_rect, colors);
    if compact {
        input_ev
    } else {
        input_ev.or_else(|| {
            paint_swatch_and_readout(
                ui,
                &painter,
                SwatchSpec {
                    card_rect: rect,
                    colors,
                    styled,
                },
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use egui::{Context, Event, PointerButton, Pos2, RawInput, Rect, Vec2};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{CielabRadialColorPicker, InteractionState, LayoutNode, WidgetId};
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::{PickerColors, UiInteractionEvent, paint_cielab_picker};

    fn step_picker(
        ctx: &Context,
        colors: PickerColors,
        styled: &StyledTree,
        events: Vec<Event>,
    ) -> Option<UiInteractionEvent> {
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
        let theme = ResolvedTheme::resolve(vstrem_domain::ThemeMode::SolarizedDark, &p, &d);
        let picker = LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
            id: WidgetId(3102),
            live_color: theme.palette.primary,
            staged_color: theme.palette.tertiary,
            variant: vstrem_ui_layout::CielabPickerVariant::Full,
            state: InteractionState::Resting,
        });
        let styled = StyledTree::from_layout(&picker, theme.clone(), &d);
        let colors = PickerColors {
            id: WidgetId(3102),
            live: theme.palette.primary,
            staged: theme.palette.tertiary,
            variant: vstrem_ui_layout::CielabPickerVariant::Full,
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
            Some(UiInteractionEvent::ColorPicked(WidgetId(3102), lab))
                if (lab.l() - theme.palette.tertiary.l()).abs() < 1e-4 && lab.a().abs() < 1e-4
        ));
        Ok(())
    }
}
