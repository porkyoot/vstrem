//! Material Design 3 Expressive switch (`UnambiguousSwitch`) and comparator (`ComparatorButton`) painters.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_domain::ThresholdComparator;
use vstrem_tokens::{LabColor, ThemePalette};
use vstrem_ui_layout::IconGlyph;
use vstrem_ui_theme::{ResolvedWidgetStyle, ThemeColor};

use super::atom_icons::{draw_focus_halo, draw_vector_icon};
use super::box_painter::to_color32;

struct SwitchThumb {
    x: f32,
    radius: f32,
    fill: LabColor,
}

/// Parameters for painting an [`vstrem_ui_layout::UnambiguousSwitch`].
pub struct SwitchDraw<'a> {
    pub checked: bool,
    pub thumb_t: f32,
    pub label: &'a str,
    pub style: &'a ResolvedWidgetStyle,
    pub palette: &'a ThemePalette,
}

fn paint_switch_label(painter: &egui::Painter, rect: Rect, track_min_x: f32, sw: &SwitchDraw<'_>) {
    let label_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 8.0, rect.min.y),
        Pos2::new((track_min_x - 10.0).max(rect.min.x + 24.0), rect.max.y),
    );
    painter.with_clip_rect(label_rect).text(
        Pos2::new(label_rect.min.x, rect.center().y),
        Align2::LEFT_CENTER,
        sw.label,
        FontId::proportional(15.0),
        to_color32(
            ThemeColor::from_lab(sw.palette.on_surface),
            sw.style.opacity,
        ),
    );
}

fn paint_switch_thumb(painter: &egui::Painter, track: Rect, sw: &SwitchDraw<'_>) {
    let op = sw.style.opacity;
    let palette = sw.palette;
    let t = sw.thumb_t.clamp(0.0, 1.0);
    let x_off = track.min.x + 16.0;
    let x_on = track.max.x - 16.0;
    let thumb = SwitchThumb {
        x: (x_on - x_off).mul_add(t, x_off),
        radius: 4.0_f32.mul_add(t, 8.0),
        fill: if t >= 0.5 {
            palette.on_primary
        } else {
            palette.outline
        },
    };
    let pos = Pos2::new(thumb.x, track.center().y);
    painter.circle_filled(
        pos,
        thumb.radius,
        to_color32(ThemeColor::from_lab(thumb.fill), op),
    );
    if t >= 0.55 {
        let check_col = to_color32(ThemeColor::from_lab(palette.primary), op);
        draw_vector_icon(painter, pos, IconGlyph::Check, check_col);
    }
}

/// Paints an M3 Expressive [`vstrem_ui_layout::UnambiguousSwitch`] with external label, `52x32` track, and thumb icon.
pub fn paint_switch(painter: &egui::Painter, rect: Rect, sw: &SwitchDraw<'_>) {
    let op = sw.style.opacity;
    let palette = sw.palette;
    let track = Rect::from_center_size(
        Pos2::new(rect.max.x - 30.0, rect.center().y),
        Vec2::new(52.0, 32.0),
    );
    paint_switch_label(painter, rect, track.min.x, sw);
    let (track_bg, track_stroke) = if sw.checked {
        (palette.primary, Stroke::NONE)
    } else {
        (
            palette.surface_container_highest,
            Stroke::new(2.0, to_color32(ThemeColor::from_lab(palette.outline), op)),
        )
    };
    painter.rect(
        track,
        CornerRadius::same(16),
        to_color32(ThemeColor::from_lab(track_bg), op),
        track_stroke,
        StrokeKind::Inside,
    );
    draw_focus_halo(painter, track, CornerRadius::same(16), sw.style);
    paint_switch_thumb(painter, track, sw);
}

/// Paints an M3 Expressive [`vstrem_ui_layout::ComparatorButton`] (`≥` / `≤`).
pub fn paint_comparator(
    painter: &egui::Painter,
    rect: Rect,
    comparator: ThresholdComparator,
    style: &ResolvedWidgetStyle,
) {
    let rounding = CornerRadius::same(14);
    let stroke = style.border.map_or(Stroke::NONE, |b| {
        Stroke::new(1.5, to_color32(b, style.opacity))
    });
    painter.rect(
        rect,
        rounding,
        to_color32(style.background, style.opacity),
        stroke,
        StrokeKind::Inside,
    );
    draw_focus_halo(painter, rect, rounding, style);
    let sym = match comparator {
        ThresholdComparator::GreaterOrEqual => "≥",
        ThresholdComparator::LessOrEqual => "≤",
    };
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        sym,
        FontId::monospace(22.0),
        to_color32(style.foreground, style.opacity),
    );
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, Rect, Vec2};
    use vstrem_domain::{ThemeMode, ThresholdComparator};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{DecoratorButtonVariant, InteractionState};
    use vstrem_ui_theme::{ResolvedTheme, resolve_button_style};

    use super::{SwitchDraw, paint_comparator, paint_switch};

    #[test]
    fn paints_switch_and_comparator_headlessly() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let style = resolve_button_style(
            &theme.palette,
            &d,
            DecoratorButtonVariant::PrimaryFilled,
            InteractionState::VrFocused,
        );
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r = Rect::from_min_size(Pos2::ZERO, Vec2::new(56.0, 56.0));
            paint_switch(
                ui.painter(),
                r,
                &SwitchDraw {
                    checked: true,
                    thumb_t: 1.0,
                    label: "Cam",
                    style: &style,
                    palette: &theme.palette,
                },
            );
            paint_switch(
                ui.painter(),
                r,
                &SwitchDraw {
                    checked: false,
                    thumb_t: 0.0,
                    label: "Cam",
                    style: &style,
                    palette: &theme.palette,
                },
            );
            paint_comparator(ui.painter(), r, ThresholdComparator::GreaterOrEqual, &style);
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        Ok(())
    }
}
