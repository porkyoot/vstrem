//! Material Design 3 Expressive molecule dispatcher (`SegmentedGroup`, `StagingCommitBar`, `ExpressionTile`).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_ui_layout::{ExpressionDetectEditTile, LayoutNode, SegmentedGroupKind, WidgetId};
use vstrem_ui_theme::ThemeColor;

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::segmented_chip_painter::paint_segmented_chip;
use super::segmented_painter::paint_connected_group;
use super::staging_bar_painter::paint_staging_bar;

fn paint_expression_meter(
    painter: &egui::Painter,
    rect: Rect,
    tile: &ExpressionDetectEditTile,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let fill_w = if tile.live_detected {
        (rect.width() - 24.0) * tile.live_intensity.get()
    } else {
        0.0
    };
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
}

fn paint_expression_tile(
    painter: &egui::Painter,
    rect: Rect,
    tile: &ExpressionDetectEditTile,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let (bg, border) = if tile.is_edit_target {
        (
            p.primary_container,
            Stroke::new(2.0, to_color32(ThemeColor::from_lab(p.primary), 1.0)),
        )
    } else {
        (
            p.surface_container_high,
            Stroke::new(
                1.0,
                to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
            ),
        )
    };
    painter.rect(
        rect,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(bg), 1.0),
        border,
        StrokeKind::Inside,
    );
    paint_expression_meter(painter, rect, tile, frame);
    painter
        .with_clip_rect(rect.shrink2(Vec2::new(10.0, 2.0)))
        .text(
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
