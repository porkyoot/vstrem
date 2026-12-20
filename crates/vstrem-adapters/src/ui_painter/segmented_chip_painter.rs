//! Material Design 3 Expressive `CustomSegmentedChip` (`Hairline` / `Dot` / `SplitCut`) painter.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_tokens::ThemePalette;
use vstrem_ui_layout::{IconGlyph, SegmentedGroupMolecule, SegmentedItem, SegmentedSeparator};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::{CornerRadii, to_color32};
use super::events::PaintFrame;
use super::segmented_painter::segment_text_box;

#[derive(Clone, Copy)]
struct ChipSegDraw {
    seg: Rect,
    selected: bool,
    sep: SegmentedSeparator,
    index: usize,
    count: usize,
}

fn chip_corners(index: usize, count: usize, sep: SegmentedSeparator) -> CornerRadius {
    let outer = 24;
    let inner = if sep == SegmentedSeparator::SplitCut {
        6
    } else {
        0
    };
    CornerRadii {
        nw: if index == 0 { outer } else { inner },
        ne: if index + 1 == count { outer } else { inner },
        se: if index + 1 == count { outer } else { inner },
        sw: if index == 0 { outer } else { inner },
    }
    .egui()
}

#[derive(Clone, Copy)]
struct ChipSepSpec<'a> {
    sep: SegmentedSeparator,
    palette: &'a ThemePalette,
}

fn paint_chip_sep(painter: &egui::Painter, bar: Rect, x: f32, spec: ChipSepSpec<'_>) {
    match spec.sep {
        SegmentedSeparator::Hairline => {
            let stroke = Stroke::new(
                1.0,
                to_color32(ThemeColor::from_lab(spec.palette.outline_variant), 1.0),
            );
            painter.line_segment(
                [Pos2::new(x, bar.min.y + 6.0), Pos2::new(x, bar.max.y - 6.0)],
                stroke,
            );
        }
        SegmentedSeparator::Dot => {
            painter.circle_filled(
                Pos2::new(x, bar.center().y),
                2.5,
                to_color32(ThemeColor::from_lab(spec.palette.outline), 1.0),
            );
        }
        SegmentedSeparator::SplitCut => {}
    }
}

fn paint_chip_segment(painter: &egui::Painter, draw: ChipSegDraw, palette: &ThemePalette) {
    let rounding = chip_corners(draw.index, draw.count, draw.sep);
    let outline = Stroke::new(1.0, to_color32(ThemeColor::from_lab(palette.outline), 1.0));
    if draw.selected {
        let fill = to_color32(ThemeColor::from_lab(palette.primary_container), 1.0);
        let active_stroke =
            Stroke::new(1.5, to_color32(ThemeColor::from_lab(palette.primary), 1.0));
        painter.rect(draw.seg, rounding, fill, active_stroke, StrokeKind::Inside);
    } else if draw.sep == SegmentedSeparator::SplitCut {
        let bg = to_color32(ThemeColor::from_lab(palette.surface_container_low), 1.0);
        painter.rect(draw.seg, rounding, bg, outline, StrokeKind::Inside);
    }
}

fn paint_chip_item(
    painter: &egui::Painter,
    draw: ChipSegDraw,
    item: &SegmentedItem,
    frame: &PaintFrame<'_>,
) {
    let palette = &frame.styled.theme.palette;
    paint_chip_segment(painter, draw, palette);
    let ink = if draw.selected {
        palette.on_primary_container
    } else {
        palette.on_surface_variant
    };
    let fg = to_color32(ThemeColor::from_lab(ink), 1.0);
    let icon = if draw.selected {
        IconGlyph::Check
    } else {
        item.icon
    };
    draw_vector_icon(
        painter,
        Pos2::new(draw.seg.min.x + 17.0, draw.seg.center().y),
        icon,
        fg,
    );
    let tbox = segment_text_box(draw.seg);
    painter.with_clip_rect(tbox).text(
        Pos2::new(tbox.min.x, draw.seg.center().y),
        Align2::LEFT_CENTER,
        frame.localizer.get(item.label),
        FontId::proportional(12.0),
        fg,
    );
}

const fn chip_gap(sep: SegmentedSeparator) -> f32 {
    match sep {
        SegmentedSeparator::Hairline => 0.0,
        SegmentedSeparator::Dot => 20.0,
        SegmentedSeparator::SplitCut => 3.0,
    }
}

fn should_draw_chip_sep(sep: SegmentedSeparator, idx: usize, selected: usize) -> bool {
    if idx == 0 {
        return false;
    }
    let touches_active =
        sep == SegmentedSeparator::Hairline && (idx == selected || idx == selected + 1);
    !touches_active
}

fn chip_sep_x(sep: SegmentedSeparator, x0: f32, gap: f32) -> f32 {
    if sep == SegmentedSeparator::Dot {
        gap.mul_add(-0.5, x0)
    } else {
        x0
    }
}

/// Paints a `CustomSegmentedChip` (`Hairline` / `Dot` / `SplitCut`).
pub fn paint_segmented_chip(
    painter: &egui::Painter,
    rect: Rect,
    group: &SegmentedGroupMolecule,
    frame: &PaintFrame<'_>,
) {
    let sep = match group.kind {
        vstrem_ui_layout::SegmentedGroupKind::CustomChip(s) => s,
        vstrem_ui_layout::SegmentedGroupKind::ExclusiveConnected => SegmentedSeparator::Hairline,
    };
    let palette = &frame.styled.theme.palette;
    let bar = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 48.0));
    let count = group.items.len().max(1);
    let gap = chip_gap(sep);
    let gaps = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(0));
    let seg_w =
        (gap.mul_add(-gaps, bar.width()) / f32::from(u16::try_from(count).unwrap_or(1))).max(36.0);
    if sep != SegmentedSeparator::SplitCut {
        let outline = Stroke::new(1.0, to_color32(ThemeColor::from_lab(palette.outline), 1.0));
        let bg = to_color32(ThemeColor::from_lab(palette.surface_container_low), 1.0);
        painter.rect(bar, CornerRadius::same(24), bg, outline, StrokeKind::Inside);
    }
    for (idx, item) in group.items.iter().enumerate() {
        let x0 = f32::from(u16::try_from(idx).unwrap_or(0)).mul_add(seg_w + gap, bar.min.x);
        let seg = Rect::from_min_size(Pos2::new(x0, bar.min.y), Vec2::new(seg_w, bar.height()));
        let draw = ChipSegDraw {
            seg,
            selected: idx == group.selected_index,
            sep,
            index: idx,
            count,
        };
        paint_chip_item(painter, draw, item, frame);
        if should_draw_chip_sep(sep, idx, group.selected_index) {
            let sep_x = chip_sep_x(sep, x0, gap);
            paint_chip_sep(painter, bar, sep_x, ChipSepSpec { sep, palette });
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_ui_layout::SegmentedSeparator;

    use super::chip_corners;

    #[test]
    fn chip_corners_match_outer_24_and_inner_seams() {
        let h_first = chip_corners(0, 3, SegmentedSeparator::Hairline);
        assert_eq!((h_first.nw, h_first.ne), (24, 0));
        let s_mid = chip_corners(1, 3, SegmentedSeparator::SplitCut);
        assert_eq!((s_mid.nw, s_mid.ne), (6, 6));
        let s_last = chip_corners(2, 3, SegmentedSeparator::SplitCut);
        assert_eq!((s_last.nw, s_last.ne), (6, 24));
    }
}
