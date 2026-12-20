//! Material Design 3 Expressive Connected Button Group (`ExclusiveConnected`) painter.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, StrokeKind, Vec2};
use vstrem_ui_layout::{SegmentedGroupMolecule, SegmentedItem};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::{CornerRadii, to_color32};
use super::events::PaintFrame;
use super::m3_badges_chips::{PillTone, TonalPillStyle, tonal_pill_style};

const fn connected_corners(idx: usize, count: usize, pressed: bool) -> CornerRadius {
    let outer = if pressed { 14 } else { 28 };
    let inner = if pressed { 14 } else { 6 };
    CornerRadii {
        nw: if idx == 0 { outer } else { inner },
        ne: if idx + 1 == count { outer } else { inner },
        se: if idx + 1 == count { outer } else { inner },
        sw: if idx == 0 { outer } else { inner },
    }
    .egui()
}

pub(super) fn segment_text_box(seg: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(seg.min.x + 30.0, seg.min.y),
        Pos2::new(seg.max.x - 6.0, seg.max.y),
    )
}

#[derive(Clone, Copy)]
struct ConnectedItemSpec<'a> {
    item: &'a SegmentedItem,
    selected: bool,
}

fn paint_connected_item(
    painter: &egui::Painter,
    seg: Rect,
    spec: ConnectedItemSpec<'_>,
    frame: &PaintFrame<'_>,
) {
    let palette = &frame.styled.theme.palette;
    let ink = if spec.selected {
        palette.on_primary_container
    } else {
        palette.on_surface
    };
    let fg = to_color32(ThemeColor::from_lab(ink), 1.0);
    draw_vector_icon(
        painter,
        Pos2::new(seg.min.x + 17.0, seg.center().y),
        spec.item.icon,
        fg,
    );
    let tbox = segment_text_box(seg);
    painter.with_clip_rect(tbox).text(
        Pos2::new(tbox.min.x, seg.center().y),
        Align2::LEFT_CENTER,
        frame.localizer.get(spec.item.label),
        FontId::proportional(13.0),
        fg,
    );
}

fn connected_segment_widths(rect_w: f32, count: usize, selected_index: usize) -> Vec<f32> {
    let total_gap = 3.0_f32 * f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(0));
    let count_f = f32::from(u16::try_from(count).unwrap_or(1));
    let base_width = ((rect_w - total_gap) / count_f).max(40.0);
    let selected_extra = base_width * 0.15;
    (0..count)
        .map(|idx| {
            base_width - selected_extra / count_f
                + if idx == selected_index {
                    selected_extra
                } else {
                    0.0
                }
        })
        .collect()
}

/// Paints an M3 Expressive Connected Button Group (`ExclusiveConnected`).
pub fn paint_connected_group(
    painter: &egui::Painter,
    rect: Rect,
    group: &SegmentedGroupMolecule,
    frame: &PaintFrame<'_>,
) {
    let count = group.items.len().max(1);
    let seg_widths = connected_segment_widths(rect.width(), count, group.selected_index);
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
        paint_connected_item(painter, seg, ConnectedItemSpec { item, selected }, frame);
        x0 += seg_w + 3.0;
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
