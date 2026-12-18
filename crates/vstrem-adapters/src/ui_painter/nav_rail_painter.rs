//! Material Design 3 Expressive Navigation Rail painter (FAB + 6 destinations + anchored badges).

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_domain::NavDestination;
use vstrem_i18n::I18nKey;
use vstrem_tokens::ThemePalette;
use vstrem_ui_layout::{IconGlyph, M3BadgeKind, StudioNavRail};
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

#[derive(Clone, Copy)]
struct RailSlot {
    rect: Rect,
    cy: f32,
    active: bool,
}

fn paint_rail_fab(painter: &egui::Painter, rect: Rect, live: bool, p: &ThemePalette) {
    let fab = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.min.y + 24.0),
        Vec2::splat(36.0),
    );
    let (bg, fg) = if live {
        (p.secondary, p.on_secondary)
    } else {
        (p.surface_container_high, p.on_surface_variant)
    };
    painter.rect_filled(
        fab,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(bg), 1.0),
    );
    draw_vector_icon(
        painter,
        fab.center(),
        IconGlyph::Camera,
        to_color32(ThemeColor::from_lab(fg), 1.0),
    );
}

fn paint_rail_dest(
    painter: &egui::Painter,
    slot: RailSlot,
    dest: &RailDest,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    let icon_pos = Pos2::new(slot.rect.center().x, slot.cy - 6.0);
    if slot.active {
        let pill = Rect::from_center_size(icon_pos, Vec2::new(56.0, 28.0));
        let fill = to_color32(ThemeColor::from_lab(p.primary_container), 1.0);
        painter.rect_filled(pill, CornerRadius::same(14), fill);
    }
    let col = if slot.active {
        p.on_primary_container
    } else {
        p.on_surface_variant
    };
    draw_vector_icon(
        painter,
        icon_pos,
        dest.icon,
        to_color32(ThemeColor::from_lab(col), 1.0),
    );
    let badge = match dest.dest {
        NavDestination::Face => Some(M3BadgeKind::LargeCount("3".to_owned())),
        NavDestination::System => Some(M3BadgeKind::SmallDot),
        _ => None,
    };
    if let Some(ref b) = badge {
        draw_m3_badge_overlay(
            painter,
            Pos2::new(icon_pos.x + 12.0, icon_pos.y - 8.0),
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
        Pos2::new(slot.rect.center().x, slot.cy + 16.0),
        Align2::CENTER_CENTER,
        frame.localizer.get(dest.label),
        FontId::proportional(10.0),
        to_color32(ThemeColor::from_lab(label_col), 1.0),
    );
}

/// Paints a composited M3 Expressive [`StudioNavRail`] with FAB, icons, active pill, and badges.
pub fn paint_nav_rail(
    painter: &egui::Painter,
    rect: Rect,
    rail: &StudioNavRail,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    painter.rect(
        rect,
        CornerRadius::same(20),
        to_color32(ThemeColor::from_lab(p.surface_container), 1.0),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
        ),
        StrokeKind::Inside,
    );
    paint_rail_fab(painter, rect, rail.shell.virtual_camera_enabled, p);
    let active_dest = rail.shell.route.destination();
    let step_h = ((rect.height() - 104.0) / 6.0).max(36.0);
    for (idx, dest) in RAIL_DESTS.iter().enumerate() {
        let cy = f32::from(u16::try_from(idx).unwrap_or(0)).mul_add(step_h, rect.min.y + 68.0);
        let slot = RailSlot {
            rect,
            cy,
            active: active_dest == dest.dest,
        };
        paint_rail_dest(painter, slot, dest, frame);
    }
    let theme_center = Pos2::new(rect.center().x, rect.max.y - 18.0);
    draw_vector_icon(
        painter,
        theme_center,
        IconGlyph::ThemeMode,
        to_color32(ThemeColor::from_lab(p.on_surface_variant), 1.0),
    );
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Shape, Vec2};
    use vstrem_domain::{NavDestination, RailShellState, StudioRoute};
    use vstrem_ui_layout::{LayoutNode, StudioNavRail, WidgetId};

    use super::{RAIL_DESTS, paint_nav_rail};
    use crate::ui_painter::events::run_headless_paint;

    fn run_rail_paint(
        route: StudioRoute,
        vcam: bool,
    ) -> Result<Vec<Shape>, Box<dyn std::error::Error>> {
        let rail = StudioNavRail {
            id: WidgetId(1),
            shell: RailShellState {
                route,
                virtual_camera_enabled: vcam,
                ..RailShellState::default()
            },
        };
        let node = LayoutNode::StudioNavRail(rail);
        run_headless_paint(&node, |painter, frame| {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(88.0, 600.0));
            paint_nav_rail(painter, rect, &rail, frame);
        })
    }

    #[test]
    fn nav_rail_paints_all_six_destinations_and_active_pill()
    -> Result<(), Box<dyn std::error::Error>> {
        let shapes_live = run_rail_paint(StudioRoute::LiveStudio, true)?;
        let shapes_face = run_rail_paint(StudioRoute::default_for(NavDestination::Face), false)?;
        let text_count = shapes_live
            .iter()
            .filter(|s| matches!(s, Shape::Text(_)))
            .count();
        assert!(text_count >= RAIL_DESTS.len());
        assert!(
            shapes_live
                .iter()
                .filter(|s| matches!(s, Shape::Rect(_)))
                .count()
                >= 3
        );
        assert_ne!(
            format!("{shapes_live:?}"),
            format!("{shapes_face:?}"),
            "changing active route and virtual camera must alter painted shapes"
        );
        Ok(())
    }
}
