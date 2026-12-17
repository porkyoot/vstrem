//! Full-screen Kitty-compatible Solarized TUI & log terminal painter (`screen-14`).

use egui::{Align2, Color32, CornerRadius, Pos2, Rect};
use vstrem_telemetry::matches_log_query;
use vstrem_ui_layout::{KittyCompatibleTuiLogTerminal, TuiLogFilterLevel};
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::tui_toolbar_painter::{mono_font, paint_tui_toolbar};

fn level_color(level: TuiLogFilterLevel, frame: &PaintFrame<'_>) -> Color32 {
    let p = &frame.styled.theme.palette;
    let lab = match level {
        TuiLogFilterLevel::All | TuiLogFilterLevel::Info => p.secondary,
        TuiLogFilterLevel::Trace => p.on_surface_variant,
        TuiLogFilterLevel::Debug => p.primary,
        TuiLogFilterLevel::Warn => p.warning,
        TuiLogFilterLevel::Error => p.error,
    };
    to_color32(ThemeColor::from_lab(lab), 1.0)
}

#[derive(Clone, Copy)]
struct LogDrawCtx<'a> {
    rect: Rect,
    start_y: f32,
    sel_bg: Color32,
    frame: &'a PaintFrame<'a>,
}

fn paint_log_entries(
    clipped: &egui::Painter,
    term: &KittyCompatibleTuiLogTerminal,
    ctx: LogDrawCtx<'_>,
) {
    let mut y = ctx.start_y;
    for entry in &term.entries {
        let level_ok =
            term.filter_level == TuiLogFilterLevel::All || entry.level == term.filter_level;
        if !level_ok || !matches_log_query(&term.search_query, &entry.line) {
            continue;
        }
        if y + 18.0 > ctx.rect.max.y - 8.0 {
            break;
        }
        if entry.selected {
            let row = Rect::from_min_size(
                Pos2::new(ctx.rect.min.x + 12.0, y - 1.0),
                egui::Vec2::new((ctx.rect.width() - 24.0).max(20.0), 17.0),
            );
            clipped.rect_filled(row, CornerRadius::same(4), ctx.sel_bg);
        }
        clipped.text(
            Pos2::new(ctx.rect.min.x + 16.0, y),
            Align2::LEFT_TOP,
            &entry.line,
            mono_font(12.0),
            level_color(entry.level, ctx.frame),
        );
        y += 18.0;
    }
}

/// Paints [`KittyCompatibleTuiLogTerminal`] on `Base03` using `Recursive Mono` and Solarized ANSI colors.
pub fn paint_kitty_tui_terminal(
    painter: &egui::Painter,
    rect: Rect,
    term: &KittyCompatibleTuiLogTerminal,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let bg = to_color32(ThemeColor::from_lab(p.surface), 1.0);
    let border = egui::Stroke::new(
        1.0,
        to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
    );
    painter.rect(
        rect,
        CornerRadius::same(24),
        bg,
        border,
        egui::StrokeKind::Inside,
    );

    paint_tui_toolbar(painter, rect, term, frame);

    let clipped = painter.with_clip_rect(rect.shrink2(egui::Vec2::new(12.0, 8.0)));
    let mut y = rect.min.y + 78.0;
    let header_ink = to_color32(ThemeColor::from_lab(p.primary), 1.0);
    for line in &term.header_lines {
        if y + 16.0 > rect.max.y {
            break;
        }
        clipped.text(
            Pos2::new(rect.min.x + 16.0, y),
            Align2::LEFT_TOP,
            line,
            mono_font(12.0),
            header_ink,
        );
        y += 17.0;
    }
    let sel_bg = to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0);
    paint_log_entries(
        &clipped,
        term,
        LogDrawCtx {
            rect,
            start_y: y + 6.0,
            sel_bg,
            frame,
        },
    );
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, Rect, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{
        InteractionState, KittyCompatibleTuiLogTerminal, LayoutNode, TuiLogEntry,
        TuiLogFilterLevel, WidgetId, solve_layout,
    };
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::super::events::{PaintFrame, ViewportTextures};
    use super::paint_kitty_tui_terminal;

    #[test]
    fn paints_kitty_tui_terminal_without_panic() -> Result<(), Box<dyn std::error::Error>> {
        let (palettes, dims) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let term = KittyCompatibleTuiLogTerminal {
            id: WidgetId(1),
            label: vstrem_i18n::I18nKey::ViewSystemLogs,
            search_query: String::new(),
            filter_level: TuiLogFilterLevel::All,
            header_lines: vec!["╭───╮".to_owned()],
            entries: vec![TuiLogEntry {
                level: TuiLogFilterLevel::Info,
                line: "INFO ok".to_owned(),
                selected: true,
            }],
            state: InteractionState::Resting,
        };
        let root = LayoutNode::KittyCompatibleTuiLogTerminal(term.clone());
        let solved = solve_layout(&root, &dims, 900, 600)?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &palettes, &dims);
        let styled = StyledTree::from_layout(&root, theme, &dims);
        let loc = vstrem_i18n::FluentLocalizer::load(vstrem_i18n::UiLocale::FrFr);
        let frame = PaintFrame {
            root: &root,
            solved: &solved,
            styled: &styled,
            localizer: &loc,
            viewport_textures: ViewportTextures::default(),
        };
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            paint_kitty_tui_terminal(
                ui.painter(),
                Rect::from_min_size(Pos2::ZERO, Vec2::new(700.0, 500.0)),
                &term,
                &frame,
            );
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        Ok(())
    }
}
