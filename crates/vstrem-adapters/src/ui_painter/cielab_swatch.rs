//! Split Live/Staged alpha-checker swatch and 4 `Recursive Mono` readout pills for the CIELAB picker.

use egui::{
    Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use vstrem_tokens::LabColor;
use vstrem_ui_theme::{StyledTree, ThemeColor};

use super::cielab_geom::PickerColors;
use super::color_bridge::{lab_color32, theme_color32_alpha};
use super::events::UiInteractionEvent;

fn c32(color: ThemeColor, alpha: u8) -> Color32 {
    theme_color32_alpha(color, alpha)
}

fn lab_c32(lab: LabColor) -> Color32 {
    lab_color32(lab)
}

fn paint_readout_pills(
    painter: &egui::Painter,
    card_rect: Rect,
    staged: LabColor,
    styled: &StyledTree,
) {
    let p = &styled.theme.palette;
    let srgb = staged.to_srgb8();
    let labels = [
        format!("L*{:.0}", staged.l()),
        format!("a*{:+.0}", staged.a()),
        format!("b*{:+.0}", staged.b()),
        format!("#{:02X}{:02X}{:02X}", srgb.r, srgb.g, srgb.b),
    ];
    let inner_w = (card_rect.width() - 28.0).max(160.0);
    let gap = 5.0_f32;
    let hex_w = (inner_w * 0.31).max(66.0);
    let chan_w = gap.mul_add(-3.0, inner_w - hex_w) / 3.0;
    let y = card_rect.max.y - 30.0;
    let mut x = card_rect.min.x + 14.0;
    for (idx, txt) in labels.iter().enumerate() {
        let w = if idx == 3 { hex_w } else { chan_w };
        let pill = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, 22.0));
        painter.rect(
            pill,
            CornerRadius::same(11),
            c32(ThemeColor::from_lab(p.surface_container_high), 255),
            Stroke::new(1.0, c32(ThemeColor::from_lab(p.outline_variant), 255)),
            StrokeKind::Inside,
        );
        painter.text(
            pill.center(),
            Align2::CENTER_CENTER,
            txt,
            FontId::monospace(10.5),
            c32(ThemeColor::from_lab(p.on_surface), 255),
        );
        x += w + gap;
    }
}

fn paint_checker_swatch(painter: &egui::Painter, rect: Rect, styled: &StyledTree) {
    let p = &styled.theme.palette;
    let col_a = c32(ThemeColor::from_lab(p.surface_alpha_checker_a), 255);
    let col_b = c32(ThemeColor::from_lab(p.surface_alpha_checker_b), 255);
    painter.rect_filled(rect, CornerRadius::same(12), col_a);
    let clipped = painter.with_clip_rect(rect);
    let tile = 8.0;
    let cols = vstrem_tokens::f32_to_usize_round_clamped((rect.width() / tile).ceil(), 64);
    let rows = vstrem_tokens::f32_to_usize_round_clamped((rect.height() / tile).ceil(), 12);
    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 1 {
                let rx = f32::from(u16::try_from(c).unwrap_or(0)).mul_add(tile, rect.min.x);
                let ry = f32::from(u16::try_from(r).unwrap_or(0)).mul_add(tile, rect.min.y);
                clipped.rect_filled(
                    Rect::from_min_size(Pos2::new(rx, ry), Vec2::splat(tile)),
                    CornerRadius::ZERO,
                    col_b,
                );
            }
        }
    }
}

fn draw_split_halves(
    painter: &egui::Painter,
    rect: Rect,
    colors: PickerColors,
    styled: &StyledTree,
) {
    let mid_x = rect.center().x;
    let live_half = Rect::from_min_max(rect.min, Pos2::new(mid_x, rect.max.y));
    let staged_half = Rect::from_min_max(Pos2::new(mid_x, rect.min.y), rect.max);
    let left_r = CornerRadius {
        nw: 12,
        sw: 12,
        ne: 2,
        se: 2,
    };
    let right_r = CornerRadius {
        nw: 2,
        sw: 2,
        ne: 12,
        se: 12,
    };
    painter.rect_filled(live_half, left_r, lab_c32(colors.live));
    painter.rect_filled(staged_half, right_r, lab_c32(colors.staged));
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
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

#[derive(Clone, Copy)]
pub(super) struct SwatchSpec<'a> {
    pub card_rect: Rect,
    pub colors: PickerColors,
    pub styled: &'a StyledTree,
}

/// Paints the split `Live / Staged` swatch over an alpha checkerboard and 4 monospace pills.
pub fn paint_swatch_and_readout(
    ui: &Ui,
    painter: &egui::Painter,
    spec: SwatchSpec<'_>,
) -> Option<UiInteractionEvent> {
    let card_rect = spec.card_rect;
    let colors = spec.colors;
    let styled = spec.styled;
    let swatch_rect = Rect::from_min_max(
        Pos2::new(card_rect.min.x + 14.0, card_rect.max.y - 66.0),
        Pos2::new(card_rect.max.x - 14.0, card_rect.max.y - 38.0),
    );
    paint_checker_swatch(painter, swatch_rect, styled);
    draw_split_halves(painter, swatch_rect, colors, styled);
    paint_readout_pills(painter, card_rect, colors.staged, styled);
    let live_half = Rect::from_min_max(
        swatch_rect.min,
        Pos2::new(swatch_rect.center().x, swatch_rect.max.y),
    );
    let reset_resp = ui.interact(
        live_half,
        ui.make_persistent_id(egui::IdSalt::new((colors.id.0, "reset_live"))),
        Sense::click(),
    );
    reset_resp
        .clicked()
        .then_some(UiInteractionEvent::ColorPicked(colors.id, colors.live))
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, RawInput, Rect, Shape, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{CielabRadialColorPicker, InteractionState, LayoutNode, WidgetId};
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::{SwatchSpec, paint_swatch_and_readout};
    use crate::ui_painter::cielab_geom::PickerColors;

    #[test]
    fn paints_four_monospace_pills_over_split_swatch() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let node = LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
            id: WidgetId(3102),
            live_color: theme.palette.primary,
            staged_color: theme.palette.tertiary,
            variant: vstrem_ui_layout::CielabPickerVariant::Full,
            state: InteractionState::Resting,
        });
        let styled = StyledTree::from_layout(&node, theme.clone(), &d);
        let colors = PickerColors {
            id: WidgetId(3102),
            live: theme.palette.primary,
            staged: theme.palette.tertiary,
            variant: vstrem_ui_layout::CielabPickerVariant::Full,
        };
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(252.0, 316.0));
        let ctx = Context::default();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let p = ui.painter().with_clip_rect(rect.expand(4.0));
            let _ = paint_swatch_and_readout(
                ui,
                &p,
                SwatchSpec {
                    card_rect: rect,
                    colors,
                    styled: &styled,
                },
            );
        });
        let text_count = out
            .shapes
            .iter()
            .filter(|s| matches!(s.shape, Shape::Text(_)))
            .count();
        assert_eq!(text_count, 4);
        out.textures_delta.clear();
        Ok(())
    }
}
