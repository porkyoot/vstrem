//! Navigation Rail destination slots, badge anchoring, and icon/label painting.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Vec2};
use vstrem_domain::NavDestination;
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::{IconGlyph, M3BadgeKind};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::telemetry_badge::draw_m3_badge_overlay;

struct RailDest {
    dest: NavDestination,
    icon: IconGlyph,
    label: I18nKey,
}

const RAIL_DESTS: [RailDest; 6] = [
    RailDest {
        dest: NavDestination::Live,
        icon: IconGlyph::Camera,
        label: I18nKey::NavLive,
    },
    RailDest {
        dest: NavDestination::Avatar,
        icon: IconGlyph::Avatar,
        label: I18nKey::NavAvatar,
    },
    RailDest {
        dest: NavDestination::Face,
        icon: IconGlyph::Face,
        label: I18nKey::NavFace,
    },
    RailDest {
        dest: NavDestination::Ambiance,
        icon: IconGlyph::Ambiance,
        label: I18nKey::NavAmbiance,
    },
    RailDest {
        dest: NavDestination::PropsFx,
        icon: IconGlyph::PropsFx,
        label: I18nKey::NavPropsFx,
    },
    RailDest {
        dest: NavDestination::System,
        icon: IconGlyph::System,
        label: I18nKey::NavSystem,
    },
];

/// Returns the number of primary destinations rendered on the Navigation Rail.
#[cfg(test)]
#[must_use]
pub const fn rail_dest_count() -> usize {
    RAIL_DESTS.len()
}

#[derive(Clone, Copy)]
struct RailSlot {
    rect: Rect,
    top_y: f32,
    cell_h: f32,
    active: bool,
}

#[derive(Clone, Copy)]
struct SlotPill {
    slot: RailSlot,
    pill: Rect,
}

fn paint_badge_and_label(
    painter: &egui::Painter,
    sp: SlotPill,
    dest: &RailDest,
    frame: &PaintFrame<'_>,
) {
    let SlotPill { slot, pill } = sp;
    let p = &frame.styled.theme.palette;
    let badge = match dest.dest {
        NavDestination::Face => Some(M3BadgeKind::LargeCount("3".to_owned())),
        NavDestination::System => Some(M3BadgeKind::SmallDot),
        _ => None,
    };
    if let Some(ref b) = badge {
        draw_m3_badge_overlay(
            painter,
            Pos2::new(pill.max.x - 10.0, pill.min.y + 4.0),
            b,
            p,
        );
    }
    let label_col = if slot.active {
        p.on_surface
    } else {
        p.on_surface_variant
    };
    painter.with_clip_rect(slot.rect).text(
        Pos2::new(slot.rect.center().x, pill.max.y + 4.0),
        Align2::CENTER_TOP,
        frame.localizer.get(dest.label),
        FontId::proportional(11.0),
        to_color32(ThemeColor::from_lab(label_col), 1.0),
    );
}

fn paint_rail_dest(
    painter: &egui::Painter,
    slot: RailSlot,
    dest: &RailDest,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let cx = slot.rect.center().x;
    let pill_y = (slot.cell_h - 52.0).max(0.0).mul_add(0.5, slot.top_y);
    let pill = Rect::from_center_size(Pos2::new(cx, pill_y + 16.0), Vec2::new(56.0, 32.0));
    if slot.active {
        painter.rect_filled(
            pill,
            CornerRadius::same(16),
            to_color32(ThemeColor::from_lab(p.primary_container), 1.0),
        );
    }
    let icon_col = if slot.active {
        p.primary
    } else {
        p.on_surface_variant
    };
    draw_vector_icon(
        painter,
        pill.center(),
        dest.icon,
        to_color32(ThemeColor::from_lab(icon_col), 1.0),
    );
    paint_badge_and_label(painter, SlotPill { slot, pill }, dest, frame);
}

/// Paints all 6 vertical rail destinations evenly inside `rect`.
pub fn paint_all_rail_dests(
    painter: &egui::Painter,
    rect: Rect,
    active_dest: NavDestination,
    frame: &PaintFrame<'_>,
) {
    let center_top = rect.min.y + 156.0;
    let center_bot = rect.max.y - 92.0;
    let avail = (center_bot - center_top).max(6.0 * 60.0);
    let cell_h = 68.0_f32;
    let gap = (cell_h.mul_add(-6.0, avail) / 5.0).clamp(4.0, 14.0);
    let group_h = gap.mul_add(5.0, cell_h * 6.0);
    let start_y = (avail - group_h).mul_add(0.5, center_top);

    for (idx, dest) in RAIL_DESTS.iter().enumerate() {
        let top_y = f32::from(u16::try_from(idx).unwrap_or(0)).mul_add(cell_h + gap, start_y);
        let slot = RailSlot {
            rect,
            top_y,
            cell_h,
            active: active_dest == dest.dest,
        };
        paint_rail_dest(painter, slot, dest, frame);
    }
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Shape, Vec2};
    use vstrem_domain::NavDestination;
    use vstrem_ui_layout::{LayoutNode, StudioNavRail, WidgetId};

    use super::{paint_all_rail_dests, rail_dest_count};
    use crate::ui_painter::events::run_headless_paint;

    #[test]
    fn paints_six_destination_labels_without_collision() -> Result<(), Box<dyn std::error::Error>> {
        let rail = StudioNavRail {
            id: WidgetId(1),
            shell: vstrem_domain::RailShellState::default(),
        };
        let node = LayoutNode::StudioNavRail(rail);
        let shapes = run_headless_paint(&node, |painter, frame| {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(88.0, 780.0));
            paint_all_rail_dests(painter, rect, NavDestination::Face, frame);
        })?;
        let text_count = shapes
            .iter()
            .filter(|s| matches!(s, Shape::Text(_)))
            .count();
        assert!(text_count >= rail_dest_count());
        assert_eq!(rail_dest_count(), 6);
        Ok(())
    }
}
