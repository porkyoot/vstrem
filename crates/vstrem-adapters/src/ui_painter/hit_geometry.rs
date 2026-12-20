//! Shared pure geometric hit-testing and rectangle layout for `StudioNavRail` and `SegmentedGroup`.

use egui::{Pos2, Rect, Vec2};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::{SegmentedGroupKind, SegmentedGroupMolecule, SegmentedSeparator, WidgetId};

/// Canonical 6 Navigation Rail destination keys in top-to-bottom order.
const NAV_RAIL_DEST_KEYS: [I18nKey; 6] = [
    I18nKey::NavLive,
    I18nKey::NavAvatar,
    I18nKey::NavFace,
    I18nKey::NavAmbiance,
    I18nKey::NavPropsFx,
    I18nKey::NavSystem,
];

/// Exact painted and hit-tested sub-rectangles of a [`vstrem_ui_layout::StudioNavRail`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavRailSlotRects {
    /// Top `56x56` Virtual Camera toggle FAB.
    pub vcam: Rect,
    /// Top-second `56x56` Inspector Collapse circular button.
    pub collapse: Rect,
    /// Six vertical `68px`-tall destination cells `(label_key, cell_rect)`.
    pub dests: [(I18nKey, Rect); 6],
    /// Bottom `56x56` Solarized Dark/Light theme toggle button.
    pub theme: Rect,
}

/// Computes the exact button and destination cell rectangles inside `rail_rect`,
/// shared 1:1 between [`super::nav_rail_painter`], [`super::nav_rail_slots`], and [`super::painter_interact`].
#[must_use]
pub fn compute_nav_rail_rects(rail_rect: Rect) -> NavRailSlotRects {
    let cx = rail_rect.center().x;
    let vcam = Rect::from_center_size(Pos2::new(cx, rail_rect.min.y + 44.0), Vec2::splat(56.0));
    let collapse = Rect::from_center_size(Pos2::new(cx, vcam.max.y + 36.0), Vec2::splat(56.0));
    let theme = Rect::from_center_size(Pos2::new(cx, rail_rect.max.y - 44.0), Vec2::splat(56.0));

    let center_top = rail_rect.min.y + 156.0;
    let center_bot = rail_rect.max.y - 92.0;
    let avail = (center_bot - center_top).max(6.0 * 60.0);
    let cell_h = 68.0_f32;
    let gap = (cell_h.mul_add(-6.0, avail) / 5.0).clamp(4.0, 14.0);
    let group_h = gap.mul_add(5.0, cell_h * 6.0);
    let start_y = (avail - group_h).mul_add(0.5, center_top);
    let cell_w = (rail_rect.width() - 12.0).max(56.0);
    let cell_x = cell_w.mul_add(-0.5, rail_rect.center().x);

    let mut dests = [(I18nKey::NavLive, Rect::NOTHING); 6];
    for (idx, &key) in NAV_RAIL_DEST_KEYS.iter().enumerate() {
        let top_y = f32::from(u16::try_from(idx).unwrap_or(0)).mul_add(cell_h + gap, start_y);
        let cell = Rect::from_min_size(Pos2::new(cell_x, top_y), Vec2::new(cell_w, cell_h));
        dests[idx] = (key, cell);
    }
    NavRailSlotRects {
        vcam,
        collapse,
        dests,
        theme,
    }
}

/// Resolves a click at `pos` inside `rail_rect` using [`compute_nav_rail_rects`].
#[must_use]
pub fn hit_test_nav_rail(rail_rect: Rect, pos: Pos2) -> I18nKey {
    let slots = compute_nav_rail_rects(rail_rect);
    if slots.vcam.contains(pos) || pos.y <= slots.vcam.max.y + 4.0 {
        return I18nKey::ShellVirtualCamera;
    }
    if slots.collapse.contains(pos) || pos.y <= slots.collapse.max.y + 6.0 {
        return I18nKey::ShellInspectorCollapse;
    }
    if slots.theme.contains(pos) || pos.y >= slots.theme.min.y - 6.0 {
        return I18nKey::ShellThemeToggle;
    }
    for (key, cell) in slots.dests {
        if cell.contains(pos) {
            return key;
        }
    }
    slots
        .dests
        .into_iter()
        .min_by(|(_, a), (_, b)| {
            (a.center().y - pos.y)
                .abs()
                .total_cmp(&(b.center().y - pos.y).abs())
        })
        .map_or(I18nKey::NavLive, |(k, _)| k)
}

/// Returns the inter-segment gap in logical pixels for a `CustomSegmentedChip` separator.
#[must_use]
pub const fn segmented_chip_gap(sep: SegmentedSeparator) -> f32 {
    match sep {
        SegmentedSeparator::Hairline => 0.0,
        SegmentedSeparator::Dot => 20.0,
        SegmentedSeparator::SplitCut => 3.0,
    }
}

fn connected_segment_rects(rect: Rect, count: usize, selected_index: usize) -> Vec<Rect> {
    let total_gap = 3.0_f32 * f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(0));
    let count_f = f32::from(u16::try_from(count).unwrap_or(1));
    let base_width = ((rect.width() - total_gap) / count_f).max(40.0);
    let selected_extra = base_width * 0.15;
    let mut x0 = rect.min.x;
    let mut out = Vec::with_capacity(count);
    for idx in 0..count {
        let extra = if idx == selected_index {
            selected_extra
        } else {
            0.0
        };
        let seg_w = base_width - selected_extra / count_f + extra;
        out.push(Rect::from_min_size(
            Pos2::new(x0, rect.min.y + 4.0),
            Vec2::new(seg_w, (rect.height() - 8.0).max(1.0)),
        ));
        x0 += seg_w + 3.0;
    }
    out
}

fn custom_chip_rects(rect: Rect, count: usize, sep: SegmentedSeparator) -> Vec<Rect> {
    let bar = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 48.0));
    let gap = segmented_chip_gap(sep);
    let gaps = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(0));
    let seg_w =
        (gap.mul_add(-gaps, bar.width()) / f32::from(u16::try_from(count).unwrap_or(1))).max(36.0);
    (0..count)
        .map(|idx| {
            let x0 = f32::from(u16::try_from(idx).unwrap_or(0)).mul_add(seg_w + gap, bar.min.x);
            Rect::from_min_size(Pos2::new(x0, bar.min.y), Vec2::new(seg_w, bar.height()))
        })
        .collect()
}

/// Computes the exact painted rectangle of every segment in `group` inside `rect`.
#[must_use]
pub fn compute_segmented_rects(rect: Rect, group: &SegmentedGroupMolecule) -> Vec<Rect> {
    if group.items.is_empty() {
        return Vec::new();
    }
    let count = group.items.len();
    match group.kind {
        SegmentedGroupKind::ExclusiveConnected => {
            connected_segment_rects(rect, count, group.selected_index)
        }
        SegmentedGroupKind::CustomChip(sep) => custom_chip_rects(rect, count, sep),
    }
}

/// Hit-tests `pos` against the exact painted segment rectangles of `group`.
#[must_use]
pub fn hit_test_segmented_group(
    rect: Rect,
    group: &SegmentedGroupMolecule,
    pos: Pos2,
) -> Option<(WidgetId, I18nKey)> {
    let seg_rects = compute_segmented_rects(rect, group);
    if seg_rects.is_empty() {
        return None;
    }
    if let Some((idx, _)) = seg_rects.iter().enumerate().find(|(_, r)| r.contains(pos)) {
        let item = group.items[idx];
        return Some((item.id, item.label));
    }
    let idx = seg_rects
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (a.center().x - pos.x)
                .abs()
                .total_cmp(&(b.center().x - pos.x).abs())
        })
        .map_or(0, |(i, _)| i);
    let item = group.items[idx];
    Some((item.id, item.label))
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Vec2};
    use vstrem_i18n::I18nKey;

    use super::{compute_nav_rail_rects, hit_test_nav_rail};

    #[test]
    fn nav_rail_rects_are_disjoint_and_cover_top_center_and_bottom_controls() {
        let rail = Rect::from_min_size(Pos2::ZERO, Vec2::new(88.0, 820.0));
        let slots = compute_nav_rail_rects(rail);
        assert!(slots.vcam.max.y < slots.collapse.min.y);
        assert!(slots.collapse.max.y < slots.dests[0].1.min.y);
        assert!(slots.dests[5].1.max.y < slots.theme.min.y);
        assert_eq!(
            hit_test_nav_rail(rail, slots.collapse.center()),
            I18nKey::ShellInspectorCollapse
        );
    }
}
