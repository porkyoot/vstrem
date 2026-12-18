//! Material Design 3 Expressive molecule dispatcher (`SegmentedGroup`, `StagingCommitBar`, `ExpressionTile`).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::{
    ExpressionDetectEditTile, IconGlyph, LayoutNode, M3BadgeKind, SegmentedGroupKind,
    StagingCommitBar, WidgetId,
};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::segmented_painter::{paint_connected_group, paint_segmented_chip};
use super::telemetry_badge::draw_m3_badge_overlay;

#[derive(Clone, Copy)]
struct PillAction {
    rect: Rect,
    icon: IconGlyph,
    label: I18nKey,
    primary: bool,
}

fn paint_staging_pill(painter: &egui::Painter, action: PillAction, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let bg = if action.primary {
        p.secondary
    } else {
        p.surface_container
    };
    let fg = if action.primary {
        p.on_secondary
    } else {
        p.on_surface
    };
    let stroke = if action.primary {
        Stroke::NONE
    } else {
        Stroke::new(1.0, to_color32(ThemeColor::from_lab(p.outline), 1.0))
    };
    painter.rect(
        action.rect,
        CornerRadius::same(20),
        to_color32(ThemeColor::from_lab(bg), 1.0),
        stroke,
        StrokeKind::Inside,
    );
    let ink = to_color32(ThemeColor::from_lab(fg), 1.0);
    draw_vector_icon(
        painter,
        Pos2::new(action.rect.min.x + 18.0, action.rect.center().y),
        action.icon,
        ink,
    );
    let label = frame.localizer.get(action.label);
    let label_galley = painter.layout_no_wrap(label.to_owned(), FontId::proportional(13.0), ink);
    let text_box = Rect::from_min_max(
        Pos2::new(action.rect.min.x + 38.0, action.rect.min.y),
        Pos2::new(action.rect.max.x - 12.0, action.rect.max.y),
    );
    let x = (action.rect.center().x - label_galley.size().x * 0.5).max(text_box.min.x);
    painter.with_clip_rect(text_box).galley(
        Pos2::new(x, action.rect.center().y - label_galley.size().y * 0.5),
        label_galley,
        ink,
    );
}

fn paint_staging_bar(
    painter: &egui::Painter,
    rect: Rect,
    bar: &StagingCommitBar,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    painter.rect(
        rect,
        CornerRadius::same(28),
        to_color32(ThemeColor::from_lab(p.surface_container_highest), 1.0),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
        ),
        StrokeKind::Inside,
    );
    let count_w = if bar.pending_count > 0 { 42.0 } else { 0.0 };
    let left_w = 96.0
        + frame
            .localizer
            .get(I18nKey::StagingDiscardDraft)
            .chars()
            .count() as f32
            * 7.0;
    let right_w = 96.0
        + frame
            .localizer
            .get(I18nKey::StagingCommitToLive)
            .chars()
            .count() as f32
            * 7.0;
    let gap = 12.0;
    let start_x = rect.center().x - (left_w + right_w + count_w + gap * 2.0) * 0.5;
    let left = Rect::from_min_size(
        Pos2::new(start_x + count_w + gap, rect.min.y + 8.0),
        Vec2::new(left_w, rect.height() - 16.0),
    );
    let right = Rect::from_min_size(
        Pos2::new(left.max.x + gap, rect.min.y + 8.0),
        Vec2::new(right_w, rect.height() - 16.0),
    );
    paint_staging_pill(
        painter,
        PillAction {
            rect: left,
            icon: IconGlyph::Discard,
            label: I18nKey::StagingDiscardDraft,
            primary: false,
        },
        frame,
    );
    paint_staging_pill(
        painter,
        PillAction {
            rect: right,
            icon: IconGlyph::Commit,
            label: I18nKey::StagingCommitToLive,
            primary: true,
        },
        frame,
    );
    if bar.pending_count > 0 {
        let count = M3BadgeKind::LargeCount(bar.pending_count.to_string());
        draw_m3_badge_overlay(
            painter,
            Pos2::new(start_x + 20.0, rect.center().y),
            &count,
            p,
        );
    }
}

fn paint_expression_tile(
    painter: &egui::Painter,
    rect: Rect,
    tile: &ExpressionDetectEditTile,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let border = if tile.is_edit_target {
        Stroke::new(2.0, to_color32(ThemeColor::from_lab(p.primary), 1.0))
    } else {
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
        )
    };
    painter.rect(
        rect,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
        border,
        StrokeKind::Inside,
    );
    let fill_w = (rect.width() - 24.0) * tile.live_intensity.get();
    let bar_bg = Rect::from_min_max(
        Pos2::new(rect.min.x + 12.0, rect.max.y - 14.0),
        Pos2::new(rect.max.x - 12.0, rect.max.y - 8.0),
    );
    painter.rect_filled(
        bar_bg,
        CornerRadius::same(3),
        to_color32(ThemeColor::from_lab(p.surface_container), 1.0),
    );
    let bar = Rect::from_min_size(
        Pos2::new(rect.min.x + 12.0, rect.max.y - 14.0),
        Vec2::new(fill_w.max(0.0), 6.0),
    );
    painter.rect_filled(
        bar,
        CornerRadius::same(3),
        to_color32(ThemeColor::from_lab(p.secondary), 1.0),
    );
    if tile.live_detected {
        painter.circle_filled(
            Pos2::new(rect.max.x - 14.0, rect.min.y + 14.0),
            4.5,
            to_color32(ThemeColor::from_lab(p.secondary), 1.0),
        );
    }
    painter.text(
        Pos2::new(rect.min.x + 12.0, rect.center().y - 4.0),
        Align2::LEFT_CENTER,
        frame.localizer.get(tile.label),
        FontId::proportional(13.0),
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

fn find_molecule(root: &LayoutNode, target: WidgetId) -> Option<&LayoutNode> {
    match root {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_molecule(c, target))
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_molecule(c, target))
        }
        LayoutNode::SegmentedGroup(g) if g.id == target => Some(root),
        LayoutNode::StagingCommitBar(b) if b.id == target => Some(root),
        LayoutNode::ExpressionDetectEditTile(t) if t.id == target => Some(root),
        _ => None,
    }
}

/// Attempts to paint an M3 Expressive molecule (`SegmentedGroup`, `StagingCommitBar`, `ExpressionTile`).
pub fn try_paint_molecule(
    painter: &egui::Painter,
    rect: Rect,
    target: WidgetId,
    frame: &PaintFrame<'_>,
) -> bool {
    let Some(node) = find_molecule(frame.root, target) else {
        return false;
    };
    match node {
        LayoutNode::SegmentedGroup(group) => match group.kind {
            SegmentedGroupKind::ExclusiveConnected => {
                paint_connected_group(painter, rect, group, frame);
            }
            SegmentedGroupKind::CustomChip(_) => {
                paint_segmented_chip(painter, rect, group, frame);
            }
        },
        LayoutNode::StagingCommitBar(bar) => paint_staging_bar(painter, rect, bar, frame),
        LayoutNode::ExpressionDetectEditTile(tile) => {
            paint_expression_tile(painter, rect, tile, frame);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use vstrem_ui_layout::{InteractionState, LayoutNode, StagingCommitBar, WidgetId};

    use super::find_molecule;

    #[test]
    fn locates_nested_staging_commit_bar() {
        let bar = LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(7),
            pending_count: 2,
            state: InteractionState::Resting,
        });
        assert!(find_molecule(&bar, WidgetId(7)).is_some());
        assert!(find_molecule(&bar, WidgetId(8)).is_none());
    }
}
