//! Floating Safe-Stream `StagingCommitBar` painter (`DiscardDraft` / `CommitToLive` + pending badge).

use egui::{CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::{IconGlyph, M3BadgeKind, StagingCommitBar};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::telemetry_badge::draw_m3_badge_overlay;

#[derive(Clone, Copy)]
struct PillAction {
    rect: Rect,
    icon: IconGlyph,
    label: I18nKey,
    primary: bool,
}

struct PillColors {
    bg: vstrem_tokens::LabColor,
    fg: vstrem_tokens::LabColor,
    stroke: Stroke,
}

fn paint_staging_pill(painter: &egui::Painter, action: PillAction, frame: &PaintFrame<'_>) {
    let p = &frame.styled.theme.palette;
    let colors = if action.primary {
        PillColors {
            bg: p.secondary,
            fg: p.on_secondary,
            stroke: Stroke::NONE,
        }
    } else {
        PillColors {
            bg: p.surface_container,
            fg: p.on_surface,
            stroke: Stroke::new(1.0, to_color32(ThemeColor::from_lab(p.outline), 1.0)),
        }
    };
    painter.rect(
        action.rect,
        CornerRadius::same(20),
        to_color32(ThemeColor::from_lab(colors.bg), 1.0),
        colors.stroke,
        StrokeKind::Inside,
    );
    let ink = to_color32(ThemeColor::from_lab(colors.fg), 1.0);
    draw_vector_icon(
        painter,
        Pos2::new(action.rect.min.x + 18.0, action.rect.center().y),
        action.icon,
        ink,
    );
    let label = frame.localizer.get(action.label);
    let galley = painter.layout_no_wrap(label.to_owned(), FontId::proportional(13.0), ink);
    let text_box = Rect::from_min_max(
        Pos2::new(action.rect.min.x + 38.0, action.rect.min.y),
        Pos2::new(action.rect.max.x - 12.0, action.rect.max.y),
    );
    let x = galley
        .size()
        .x
        .mul_add(-0.5, action.rect.center().x)
        .max(text_box.min.x);
    painter.with_clip_rect(text_box).galley(
        Pos2::new(x, galley.size().y.mul_add(-0.5, action.rect.center().y)),
        galley,
        ink,
    );
}

fn measure_pill_width(painter: &egui::Painter, text: &str) -> f32 {
    painter
        .layout_no_wrap(
            text.to_owned(),
            FontId::proportional(13.0),
            egui::Color32::TRANSPARENT,
        )
        .size()
        .x
        + 56.0
}

struct StagingBarRects {
    start_x: f32,
    left: Rect,
    right: Rect,
}

fn staging_bar_rects(rect: Rect, widths: (f32, f32), pending_count: usize) -> StagingBarRects {
    let (discard_w, commit_w) = widths;
    let count_w = if pending_count > 0 { 32.0 } else { 0.0 };
    let gap = 10.0;
    let fixed_w = if pending_count > 0 {
        f32::mul_add(gap, 2.0, count_w)
    } else {
        gap
    };
    let avail_pills = (rect.width() - 24.0 - fixed_w).max(80.0);
    let sum_pills = (discard_w + commit_w).max(1.0);
    let scale = (avail_pills / sum_pills).min(1.0);
    let eff_discard_w = discard_w * scale;
    let eff_commit_w = commit_w * scale;
    let total_w = fixed_w + eff_discard_w + eff_commit_w;
    let start_x = f32::mul_add(total_w, -0.5, rect.center().x).max(rect.min.x + 12.0);
    let left_x = if pending_count > 0 {
        start_x + count_w + gap
    } else {
        start_x
    };
    let left = Rect::from_min_size(
        Pos2::new(left_x, rect.min.y + 8.0),
        Vec2::new(eff_discard_w, rect.height() - 16.0),
    );
    let right = Rect::from_min_size(
        Pos2::new(left.max.x + gap, rect.min.y + 8.0),
        Vec2::new(eff_commit_w, rect.height() - 16.0),
    );
    StagingBarRects {
        start_x,
        left,
        right,
    }
}

pub(super) fn paint_staging_bar(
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
    let discard_w = measure_pill_width(painter, frame.localizer.get(I18nKey::StagingDiscardDraft));
    let commit_w = measure_pill_width(painter, frame.localizer.get(I18nKey::StagingCommitToLive));
    let rects = staging_bar_rects(rect, (discard_w, commit_w), bar.pending_count);
    paint_staging_pill(
        painter,
        PillAction {
            rect: rects.left,
            icon: IconGlyph::Discard,
            label: I18nKey::StagingDiscardDraft,
            primary: false,
        },
        frame,
    );
    paint_staging_pill(
        painter,
        PillAction {
            rect: rects.right,
            icon: IconGlyph::Check,
            label: I18nKey::StagingCommitToLive,
            primary: true,
        },
        frame,
    );
    if bar.pending_count > 0 {
        let count = M3BadgeKind::LargeCount(bar.pending_count.to_string());
        draw_m3_badge_overlay(
            painter,
            Pos2::new(rects.start_x + 14.0, rect.center().y),
            &count,
            p,
        );
    }
}

pub(super) fn hit_test_staging_bar(
    painter: &egui::Painter,
    rect: Rect,
    pos: Pos2,
    frame: &PaintFrame<'_>,
) -> I18nKey {
    let pending = super::events::find_layout_node(frame.root, &|n| match n {
        vstrem_ui_layout::LayoutNode::StagingCommitBar(b) => Some(b.pending_count),
        _ => None,
    })
    .unwrap_or(0);
    let discard_w = measure_pill_width(painter, frame.localizer.get(I18nKey::StagingDiscardDraft));
    let commit_w = measure_pill_width(painter, frame.localizer.get(I18nKey::StagingCommitToLive));
    let rects = staging_bar_rects(rect, (discard_w, commit_w), pending);
    let split_x = f32::midpoint(rects.left.max.x, rects.right.min.x);
    if pos.x <= split_x {
        I18nKey::StagingDiscardDraft
    } else {
        I18nKey::StagingCommitToLive
    }
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Vec2};

    use super::staging_bar_rects;

    #[test]
    fn staging_bar_rects_reserve_badge_space_and_avoid_overlap() {
        let bar = Rect::from_min_size(Pos2::ZERO, Vec2::new(520.0, 56.0));
        let rects = staging_bar_rects(bar, (180.0, 190.0), 3);
        assert!(rects.left.min.x > rects.start_x + 32.0);
        assert!(rects.right.min.x >= rects.left.max.x + 10.0);
        assert!(rects.right.max.x <= bar.max.x);
    }
}
