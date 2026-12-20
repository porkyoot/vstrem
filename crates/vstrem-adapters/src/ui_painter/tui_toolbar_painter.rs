//! Toolbar painter for [`KittyCompatibleTuiLogTerminal`] (`screen-14`).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_i18n::{I18nKey, SystemI18nKey};
use vstrem_ui_layout::{KittyCompatibleTuiLogTerminal, TuiLogFilterLevel};
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::{PaintFrame, UiInteractionEvent};

pub const fn mono_font(size: f32) -> FontId {
    FontId::monospace(size)
}

fn paint_search_box(painter: &egui::Painter, rect: Rect, query: &str, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let chip_bg = to_color32(ThemeColor::from_lab(p.surface_container), 1.0);
    let ink = to_color32(ThemeColor::from_lab(p.on_surface), 1.0);
    let muted = to_color32(ThemeColor::from_lab(p.on_surface_variant), 1.0);
    let border = Stroke::new(
        1.0,
        to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
    );
    let search_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + 12.0, rect.min.y + 10.0),
        Vec2::new(170.0, 28.0),
    );
    painter.rect(
        search_rect,
        CornerRadius::same(14),
        chip_bg,
        border,
        StrokeKind::Inside,
    );
    let query_txt = if query.is_empty() {
        frame
            .localizer
            .get(I18nKey::System(SystemI18nKey::TuiSearchPlaceholder))
    } else {
        query
    };
    painter.text(
        Pos2::new(search_rect.min.x + 10.0, search_rect.center().y),
        Align2::LEFT_CENTER,
        query_txt,
        mono_font(11.5),
        if query.is_empty() { muted } else { ink },
    );
}

fn paint_level_chips(
    painter: &egui::Painter,
    rect: Rect,
    term: &KittyCompatibleTuiLogTerminal,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let chip_bg = to_color32(ThemeColor::from_lab(p.surface_container), 1.0);
    let active_bg = to_color32(ThemeColor::from_lab(p.primary_container), 1.0);
    let ink = to_color32(ThemeColor::from_lab(p.on_surface), 1.0);
    let border = Stroke::new(
        1.0,
        to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
    );
    let levels = [
        (TuiLogFilterLevel::All, SystemI18nKey::TuiLevelAll),
        (TuiLogFilterLevel::Trace, SystemI18nKey::TuiLevelTrace),
        (TuiLogFilterLevel::Debug, SystemI18nKey::TuiLevelDebug),
        (TuiLogFilterLevel::Info, SystemI18nKey::TuiLevelInfo),
        (TuiLogFilterLevel::Warn, SystemI18nKey::TuiLevelWarn),
        (TuiLogFilterLevel::Error, SystemI18nKey::TuiLevelError),
    ];
    let mut cx = rect.min.x + 192.0;
    for (lvl, key) in levels {
        let pill = Rect::from_min_size(Pos2::new(cx, rect.min.y + 10.0), Vec2::new(56.0, 28.0));
        if pill.max.x <= rect.max.x - 12.0 {
            let fill = if term.filter_level == lvl {
                active_bg
            } else {
                chip_bg
            };
            painter.rect(
                pill,
                CornerRadius::same(6),
                fill,
                border,
                StrokeKind::Inside,
            );
            painter.text(
                pill.center(),
                Align2::CENTER_CENTER,
                frame.localizer.get(I18nKey::System(key)),
                mono_font(10.5),
                ink,
            );
        }
        cx += 59.0;
    }
}

fn paint_action_pills(painter: &egui::Painter, rect: Rect, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let chip_bg = to_color32(ThemeColor::from_lab(p.surface_container), 1.0);
    let ink = to_color32(ThemeColor::from_lab(p.on_surface), 1.0);
    let border = Stroke::new(
        1.0,
        to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
    );
    let actions = [
        (SystemI18nKey::TuiCopySelected, 118.0),
        (SystemI18nKey::TuiCopyAll, 102.0),
        (SystemI18nKey::TuiExportScrubbed, 200.0),
    ];
    let mut ax = rect.max.x - 12.0;
    for (key, w) in actions.into_iter().rev() {
        let pill = Rect::from_min_size(Pos2::new(ax - w, rect.min.y + 44.0), Vec2::new(w, 24.0));
        if pill.min.x >= rect.min.x + 12.0 {
            painter.rect(
                pill,
                CornerRadius::same(12),
                chip_bg,
                border,
                StrokeKind::Inside,
            );
            painter.text(
                pill.center(),
                Align2::CENTER_CENTER,
                frame.localizer.get(I18nKey::System(key)),
                mono_font(10.0),
                ink,
            );
        }
        ax -= w + 6.0;
    }
}

/// Paints the top search, level filter, and export action bar of [`KittyCompatibleTuiLogTerminal`].
pub fn paint_tui_toolbar(
    painter: &egui::Painter,
    rect: Rect,
    term: &KittyCompatibleTuiLogTerminal,
    frame: &PaintFrame<'_>,
) {
    paint_search_box(painter, rect, &term.search_query, frame);
    paint_level_chips(painter, rect, term, frame);
    paint_action_pills(painter, rect, frame);
}

/// Resolves clicks on the 6 TUI log filter level chips (`ALL..ERROR`) and 3 export action pills.
pub(super) fn interact_tui_filter_chips(
    term: &KittyCompatibleTuiLogTerminal,
    rect: Rect,
    pos: Pos2,
) -> Option<UiInteractionEvent> {
    let levels = [
        TuiLogFilterLevel::All,
        TuiLogFilterLevel::Trace,
        TuiLogFilterLevel::Debug,
        TuiLogFilterLevel::Info,
        TuiLogFilterLevel::Warn,
        TuiLogFilterLevel::Error,
    ];
    let mut cx = rect.min.x + 192.0;
    for lvl in levels {
        let pill = Rect::from_min_size(Pos2::new(cx, rect.min.y + 10.0), Vec2::new(56.0, 28.0));
        if pill.contains(pos) {
            return Some(UiInteractionEvent::TuiFilterSelected(term.id, lvl));
        }
        cx += 59.0;
    }
    let actions = [
        (SystemI18nKey::TuiCopySelected, 118.0),
        (SystemI18nKey::TuiCopyAll, 102.0),
        (SystemI18nKey::TuiExportScrubbed, 200.0),
    ];
    let mut ax = rect.max.x - 12.0;
    for (key, w) in actions.into_iter().rev() {
        let pill = Rect::from_min_size(Pos2::new(ax - w, rect.min.y + 44.0), Vec2::new(w, 24.0));
        if pill.contains(pos) {
            return Some(UiInteractionEvent::Clicked(term.id, I18nKey::System(key)));
        }
        ax -= w + 6.0;
    }
    None
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, RawInput, Rect, Shape, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_i18n::{FluentLocalizer, I18nKey, UiLocale};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{
        InteractionState, KittyCompatibleTuiLogTerminal, LayoutNode, TuiLogFilterLevel, WidgetId,
        solve_layout,
    };
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::{PaintFrame, paint_tui_toolbar};

    #[test]
    fn paints_tui_toolbar_search_levels_and_action_pills() -> Result<(), Box<dyn std::error::Error>>
    {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let term = KittyCompatibleTuiLogTerminal {
            id: WidgetId(1),
            label: I18nKey::NavSystem,
            search_query: "pipewire".to_owned(),
            filter_level: TuiLogFilterLevel::Warn,
            header_lines: Vec::new(),
            entries: Vec::new(),
            state: InteractionState::Resting,
        };
        let node = LayoutNode::KittyCompatibleTuiLogTerminal(term.clone());
        let solved = solve_layout(&node, &d, 1200, 700)?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let styled = StyledTree::from_layout(&node, theme, &d);
        let loc = FluentLocalizer::load(UiLocale::EnUs);
        let frame = PaintFrame {
            root: &node,
            solved: &solved,
            styled: &styled,
            localizer: &loc,
            viewport_textures: super::super::events::ViewportTextures::default(),
            switch_progress: None,
        };
        let ctx = Context::default();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 96.0));
            paint_tui_toolbar(ui.painter(), rect, &term, &frame);
        });
        out.textures_delta.clear();
        let rect_count = out
            .shapes
            .iter()
            .filter(|s| matches!(s.shape, Shape::Rect(_)))
            .count();
        let text_count = out
            .shapes
            .iter()
            .filter(|s| matches!(s.shape, Shape::Text(_)))
            .count();
        // 1 search box + 6 level chips + 3 action pills = 10 rects and 10 texts
        assert_eq!(rect_count, 10);
        assert_eq!(text_count, 10);
        Ok(())
    }
}
