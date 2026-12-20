//! Rounded Solarized telemetry header box and vector sparkline bar painter for Kitty TUI.

use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::tui_toolbar_painter::mono_font;

const SPARK_LEVELS: [(char, f32); 8] = [
    ('▁', 0.16),
    ('▂', 0.28),
    ('▃', 0.40),
    ('▄', 0.52),
    ('▅', 0.64),
    ('▆', 0.76),
    ('▇', 0.88),
    ('█', 1.00),
];

const fn is_box_char(c: char) -> bool {
    matches!(c, '╭' | '╮' | '╰' | '╯' | '─' | '│')
}

fn spark_level(c: char) -> Option<f32> {
    SPARK_LEVELS
        .iter()
        .find_map(|&(ch, h)| (ch == c).then_some(h))
}

fn clean_header_line(raw: &str) -> String {
    raw.chars()
        .filter(|&c| !is_box_char(c) && spark_level(c).is_none())
        .collect::<String>()
        .trim()
        .to_owned()
}

fn paint_spark_bars(clipped: &egui::Painter, rect: Rect, raw: &str, color: Color32) {
    let bars: Vec<f32> = raw.chars().filter_map(spark_level).collect();
    if bars.is_empty() {
        return;
    }
    let count_f = f32::from(u8::try_from(bars.len()).unwrap_or(0));
    let start_x = count_f.mul_add(-6.0, rect.max.x - 16.0);
    for (i, h) in bars.iter().enumerate() {
        let bar_h = (h * 14.0).max(2.0);
        let x = f32::from(u8::try_from(i).unwrap_or(0)).mul_add(6.0, start_x);
        let bar = Rect::from_min_size(
            Pos2::new(x, rect.center().y + 7.0 - bar_h),
            Vec2::new(4.0, bar_h),
        );
        clipped.rect_filled(bar, CornerRadius::same(1), color);
    }
}

/// Paints the pinned Solarized telemetry header box and returns the `y` coordinate for log entries.
pub fn paint_tui_header_box(
    clipped: &egui::Painter,
    rect: Rect,
    header_lines: &[String],
    frame: &PaintFrame<'_>,
) -> f32 {
    let p = &frame.styled.theme.palette;
    let body_lines: Vec<(String, &str)> = header_lines
        .iter()
        .map(|l| (clean_header_line(l), l.as_str()))
        .filter(|(c, _)| !c.is_empty())
        .collect();
    if body_lines.is_empty() {
        return rect.min.y + 78.0;
    }
    let box_h = f32::from(u8::try_from(body_lines.len()).unwrap_or(1)).mul_add(18.0, 14.0);
    let box_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + 12.0, rect.min.y + 76.0),
        Vec2::new((rect.width() - 24.0).max(120.0), box_h),
    );
    let header_ink = to_color32(ThemeColor::from_lab(p.primary), 1.0);
    clipped.rect(
        box_rect,
        CornerRadius::same(10),
        to_color32(ThemeColor::from_lab(p.surface_container_low), 1.0),
        Stroke::new(1.0, header_ink),
        StrokeKind::Inside,
    );
    let mut y = box_rect.min.y + 8.0;
    for (clean, raw) in &body_lines {
        clipped.text(
            Pos2::new(box_rect.min.x + 12.0, y),
            Align2::LEFT_TOP,
            clean,
            mono_font(11.5),
            header_ink,
        );
        let row_rect = Rect::from_min_size(
            Pos2::new(box_rect.min.x, y),
            Vec2::new(box_rect.width(), 16.0),
        );
        paint_spark_bars(clipped, row_rect, raw, header_ink);
        y += 18.0;
    }
    box_rect.max.y + 10.0
}

#[cfg(test)]
mod tests {
    use super::{clean_header_line, spark_level};

    #[test]
    fn strips_box_chars_and_maps_sparkline_levels() {
        assert_eq!(clean_header_line("│ VRM: test ▁▃█ │"), "VRM: test");
        assert_eq!(clean_header_line("╭──────╮"), "");
        assert_eq!(spark_level('▁'), Some(0.16));
        assert_eq!(spark_level('█'), Some(1.00));
        assert_eq!(spark_level('x'), None);
    }
}
