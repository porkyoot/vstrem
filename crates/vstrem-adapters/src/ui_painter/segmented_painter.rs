//! Material Design 3 Expressive Connected Button Group & Custom Segmented Chip painter.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_tokens::ThemePalette;
use vstrem_ui_layout::{IconGlyph, SegmentedGroupMolecule, SegmentedItem, SegmentedSeparator};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::m3_badges_chips::{PillTone, TonalPillStyle, tonal_pill_style};

const fn connected_corners(idx: usize, count: usize, pressed: bool) -> CornerRadius {
    let outer = if pressed { 14 } else { 28 };
    let inner = if pressed { 14 } else { 6 };
    super::box_painter::CornerRadii {
        nw: if idx == 0 { outer } else { inner },
        ne: if idx + 1 == count { outer } else { inner },
        se: if idx + 1 == count { outer } else { inner },
        sw: if idx == 0 { outer } else { inner },
    }
    .egui()
}

fn paint_segment_text(painter: &egui::Painter, seg: Rect, item: &SegmentedItem, fg: egui::Color32) {
    let icon_pos = Pos2::new(seg.min.x + 17.0, seg.center().y);
    draw_vector_icon(painter, icon_pos, item.icon, fg);
}

fn segment_text_box(seg: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(seg.min.x + 30.0, seg.min.y),
        Pos2::new(seg.max.x - 6.0, seg.max.y),
    )
}

fn paint_connected_item(
    painter: &egui::Painter,
    seg: Rect,
    item: &SegmentedItem,
    selected: bool,
    frame: &PaintFrame<'_>,
) {
    let palette = &frame.styled.theme.palette;
    let ink = if selected {
        palette.on_primary_container
    } else {
        palette.on_surface
    };
    let fg = to_color32(ThemeColor::from_lab(ink), 1.0);
    draw_vector_icon(
        painter,
        Pos2::new(seg.min.x + 17.0, seg.center().y),
        item.icon,
        fg,
    );
    let tbox = segment_text_box(seg);
    painter.with_clip_rect(tbox).text(
        Pos2::new(tbox.min.x, seg.center().y),
        Align2::LEFT_CENTER,
        frame.localizer.get(item.label),
        FontId::proportional(13.0),
        fg,
    );
}

/// Paints an M3 Expressive Connected Button Group (`ExclusiveConnected`).
pub fn paint_connected_group(
    painter: &egui::Painter,
    rect: Rect,
    group: &SegmentedGroupMolecule,
    frame: &PaintFrame<'_>,
) {
    let count = group.items.len().max(1);
    let gap = 3.0_f32;
    let total_gap = gap * f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(0));
    let base_width =
        ((rect.width() - total_gap) / f32::from(u16::try_from(count).unwrap_or(1))).max(40.0);
    let selected_extra = base_width * 0.15;
    let seg_widths: Vec<f32> = group
        .items
        .iter()
        .enumerate()
        .map(|(idx, _)| {
            base_width - selected_extra / count as f32
                + if idx == group.selected_index {
                    selected_extra
                } else {
                    0.0
                }
        })
        .collect();
    let palette = &frame.styled.theme.palette;
    let mut x0 = rect.min.x;
    for (idx, item) in group.items.iter().enumerate() {
        let seg_w = seg_widths[idx];
        let seg = Rect::from_min_size(
            Pos2::new(x0, rect.min.y + 4.0),
            Vec2::new(seg_w, rect.height() - 8.0),
        );
        let selected = idx == group.selected_index;
        let pressed = selected && group.state == vstrem_ui_layout::InteractionState::Pressed;
        let tone = if selected {
            PillTone::Selected
        } else {
            PillTone::UnselectedElevated
        };
        let sty: TonalPillStyle = tonal_pill_style(tone, palette);
        painter.rect(
            seg,
            connected_corners(idx, count, pressed),
            to_color32(ThemeColor::from_lab(sty.fill), 1.0),
            sty.stroke,
            StrokeKind::Inside,
        );
        paint_connected_item(painter, seg, item, selected, frame);
        x0 += seg_w + gap;
    }
}

fn paint_chip_sep(
    painter: &egui::Painter,
    x: f32,
    bar: Rect,
    sep: SegmentedSeparator,
    palette: &ThemePalette,
) {
    match sep {
        SegmentedSeparator::Hairline => {
            let stroke = Stroke::new(
                1.0,
                to_color32(ThemeColor::from_lab(palette.outline_variant), 1.0),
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
                to_color32(ThemeColor::from_lab(palette.outline), 1.0),
            );
        }
        SegmentedSeparator::SplitCut => {}
    }
}

#[derive(Clone, Copy)]
struct ChipSegDraw {
    seg: Rect,
    selected: bool,
    sep: SegmentedSeparator,
    index: usize,
    count: usize,
}

fn chip_corners(index: usize, count: usize, sep: SegmentedSeparator) -> CornerRadius {
    let outer = if sep == SegmentedSeparator::SplitCut {
        28
    } else {
        8
    };
    let inner = if sep == SegmentedSeparator::SplitCut {
        6
    } else {
        0
    };
    super::box_painter::CornerRadii {
        nw: if index == 0 { outer } else { inner },
        ne: if index + 1 == count { outer } else { inner },
        se: if index + 1 == count { outer } else { inner },
        sw: if index == 0 { outer } else { inner },
    }
    .egui()
}

fn paint_chip_segment(painter: &egui::Painter, draw: ChipSegDraw, palette: &ThemePalette) {
    let rounding = chip_corners(draw.index, draw.count, draw.sep);
    let outline = Stroke::new(1.0, to_color32(ThemeColor::from_lab(palette.outline), 1.0));
    if draw.selected {
        let fill = to_color32(ThemeColor::from_lab(palette.secondary_container), 1.0);
        painter.rect_filled(draw.seg.shrink(1.0), rounding, fill);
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
        palette.on_secondary_container
    } else {
        palette.on_surface_variant
    };
    let fg = to_color32(ThemeColor::from_lab(ink), 1.0);
    let drawn = SegmentedItem {
        icon: if draw.selected {
            IconGlyph::Check
        } else {
            item.icon
        },
        ..*item
    };
    paint_segment_text(painter, draw.seg, &drawn, fg);
    let tbox = segment_text_box(draw.seg);
    painter.with_clip_rect(tbox).text(
        Pos2::new(tbox.min.x, draw.seg.center().y),
        Align2::LEFT_CENTER,
        frame.localizer.get(item.label),
        FontId::proportional(12.0),
        fg,
    );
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
    let gap: f32 = if sep == SegmentedSeparator::SplitCut {
        3.0
    } else {
        0.0
    };
    let gaps = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(0));
    let seg_w =
        (gap.mul_add(-gaps, bar.width()) / f32::from(u16::try_from(count).unwrap_or(1))).max(36.0);
    if sep != SegmentedSeparator::SplitCut {
        let outline = Stroke::new(1.0, to_color32(ThemeColor::from_lab(palette.outline), 1.0));
        let bg = to_color32(ThemeColor::from_lab(palette.surface_container_low), 1.0);
        painter.rect(bar, CornerRadius::same(10), bg, outline, StrokeKind::Inside);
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
        if idx > 0 {
            paint_chip_sep(painter, x0, bar, sep, palette);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::connected_corners;

    #[test]
    fn connected_group_keeps_inner_seams_even_when_selected() {
        let first = connected_corners(0, 3, false);
        assert_eq!((first.nw, first.ne), (28, 6));
        let selected = connected_corners(1, 3, false);
        assert_eq!((selected.nw, selected.ne), (6, 6));
        let pressed = connected_corners(1, 3, true);
        assert_eq!((pressed.nw, pressed.ne), (14, 14));
        let last = connected_corners(2, 3, false);
        assert_eq!((last.nw, last.ne), (6, 28));
    }
}
