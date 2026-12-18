//! M3 Expressive `ThickScrollSliderTrack` painter (`sliders-overview.png`, `28px` track + `6px` cutout).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, Vec2};
use vstrem_tokens::ThemePalette;
use vstrem_ui_layout::{LayoutNode, SliderKind, WidgetId};
use vstrem_ui_theme::{ResolvedWidgetStyle, ThemeColor};

use super::atom_icons::draw_focus_halo;
use super::box_painter::to_color32;
use super::events::PaintFrame;

/// Parameters for painting a `ThickScrollSliderTrack`.
pub struct SliderTrackDraw<'a> {
    pub value_norm: f32,
    pub value_text: &'a str,
    pub palette: &'a ThemePalette,
    pub style: &'a ResolvedWidgetStyle,
}

/// Paints an M3 Expressive `ThickScrollSliderTrack` inside a `56px` VR touch zone.
pub fn paint_thick_scroll_slider_track(
    painter: &egui::Painter,
    rect: Rect,
    draw: &SliderTrackDraw<'_>,
) {
    let t = draw.value_norm.clamp(0.0, 1.0);
    let badge_w = 52.0;
    let track_area = Rect::from_min_max(
        Pos2::new(rect.min.x + 4.0, rect.center().y - 14.0),
        Pos2::new(
            (rect.max.x - badge_w - 8.0).max(rect.min.x + 64.0),
            rect.center().y + 14.0,
        ),
    );
    let handle_x = track_area.width().mul_add(t, track_area.min.x);
    let cutout_half = 8.0;
    let active_max_x = (handle_x - cutout_half).max(track_area.min.x);
    let inactive_min_x = (handle_x + cutout_half).min(track_area.max.x);
    let op = draw.style.opacity;

    if active_max_x > track_area.min.x + 2.0 {
        let active_rect =
            Rect::from_min_max(track_area.min, Pos2::new(active_max_x, track_area.max.y));
        painter.rect_filled(
            active_rect,
            CornerRadius {
                nw: 14,
                sw: 14,
                ne: 4,
                se: 4,
            },
            to_color32(ThemeColor::from_lab(draw.palette.primary), op),
        );
    }
    if track_area.max.x > inactive_min_x + 2.0 {
        let inactive_rect =
            Rect::from_min_max(Pos2::new(inactive_min_x, track_area.min.y), track_area.max);
        painter.rect_filled(
            inactive_rect,
            CornerRadius {
                nw: 4,
                sw: 4,
                ne: 14,
                se: 14,
            },
            to_color32(ThemeColor::from_lab(draw.palette.primary_container), op),
        );
        let stop_dot = Pos2::new(inactive_rect.max.x - 8.0, inactive_rect.center().y);
        painter.circle_filled(
            stop_dot,
            2.0,
            to_color32(ThemeColor::from_lab(draw.palette.primary), op),
        );
    }
    let thumb_rect = Rect::from_center_size(
        Pos2::new(handle_x, track_area.center().y),
        Vec2::new(4.0, 36.0),
    );
    painter.rect_filled(
        thumb_rect,
        CornerRadius::same(2),
        to_color32(ThemeColor::from_lab(draw.palette.primary), op),
    );
    draw_focus_halo(painter, track_area, CornerRadius::same(14), draw.style);

    let badge_rect = Rect::from_min_max(
        Pos2::new(track_area.max.x + 8.0, rect.center().y - 13.0),
        Pos2::new(rect.max.x - 2.0, rect.center().y + 13.0),
    );
    painter.rect(
        badge_rect,
        CornerRadius::same(13),
        to_color32(
            ThemeColor::from_lab(draw.palette.surface_container_high),
            1.0,
        ),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(draw.palette.outline_variant), 1.0),
        ),
        egui::StrokeKind::Inside,
    );
    painter.text(
        badge_rect.center(),
        Align2::CENTER_CENTER,
        draw.value_text,
        FontId::monospace(12.0),
        to_color32(ThemeColor::from_lab(draw.palette.on_surface), 1.0),
    );
}

fn find_slider(node: &LayoutNode, target: WidgetId) -> Option<&vstrem_ui_layout::SliderMolecule> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_slider(c, target))
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_slider(c, target))
        }
        LayoutNode::Slider(s) if s.id == target => Some(s),
        _ => None,
    }
}

/// Dispatches `LayoutNode::Slider` horizontal thick tracks to `paint_thick_scroll_slider_track`.
pub fn try_paint_slider(
    painter: &egui::Painter,
    rect: Rect,
    id: WidgetId,
    frame: &PaintFrame<'_>,
) -> bool {
    let Some(slider) = find_slider(frame.root, id) else {
        return false;
    };
    let Some(style) = frame.styled.styles.get(&id) else {
        return false;
    };
    let SliderKind::VrStepperHorizontal { value } = slider.kind else {
        return false;
    };
    let pct = vstrem_tokens::f32_to_u8_round(value.get() * 100.0);
    let text = format!("{pct}%");
    paint_thick_scroll_slider_track(
        painter,
        rect,
        &SliderTrackDraw {
            value_norm: value.get(),
            value_text: &text,
            palette: &frame.styled.theme.palette,
            style,
        },
    );
    true
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, Rect, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{DecoratorButtonVariant, InteractionState};
    use vstrem_ui_theme::{ResolvedTheme, resolve_button_style};

    use super::{SliderTrackDraw, paint_thick_scroll_slider_track};

    #[test]
    fn paints_thick_scroll_slider_track_headlessly() -> Result<(), vstrem_tokens::TokenError> {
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
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(224.0, 56.0));
            paint_thick_scroll_slider_track(
                ui.painter(),
                rect,
                &SliderTrackDraw {
                    value_norm: 0.65,
                    value_text: "65%",
                    palette: &theme.palette,
                    style: &style,
                },
            );
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        Ok(())
    }
}
