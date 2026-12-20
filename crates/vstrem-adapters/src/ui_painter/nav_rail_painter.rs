//! Material Design 3 Expressive Navigation Rail painter (56x56 `VCam` + collapse + 6 destinations + theme).

use egui::{CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use vstrem_tokens::ThemePalette;
use vstrem_ui_layout::{IconGlyph, StudioNavRail};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::nav_rail_slots::paint_all_rail_dests;

fn paint_rail_top_cluster(painter: &egui::Painter, rect: Rect, live: bool, p: &ThemePalette) {
    let cx = rect.center().x;
    let fab = Rect::from_center_size(Pos2::new(cx, rect.min.y + 44.0), Vec2::splat(56.0));
    let (bg, fg) = if live {
        (p.secondary, p.on_secondary)
    } else {
        (p.surface_container_high, p.on_surface_variant)
    };
    painter.rect_filled(
        fab,
        CornerRadius::same(16),
        to_color32(ThemeColor::from_lab(bg), 1.0),
    );
    draw_vector_icon(
        painter,
        fab.center(),
        IconGlyph::Camera,
        to_color32(ThemeColor::from_lab(fg), 1.0),
    );

    let collapse = Rect::from_center_size(Pos2::new(cx, fab.max.y + 36.0), Vec2::splat(56.0));
    painter.rect(
        collapse,
        CornerRadius::same(28),
        to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 0.7),
        ),
        StrokeKind::Inside,
    );
    draw_vector_icon(
        painter,
        collapse.center(),
        IconGlyph::Chevron,
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

fn paint_rail_theme_toggle(painter: &egui::Painter, rect: Rect, p: &ThemePalette) {
    let btn = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.max.y - 44.0),
        Vec2::splat(56.0),
    );
    painter.rect(
        btn,
        CornerRadius::same(28),
        to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 0.7),
        ),
        StrokeKind::Inside,
    );
    draw_vector_icon(
        painter,
        btn.center(),
        IconGlyph::ThemeMode,
        to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
    );
}

/// Paints a composited M3 Expressive [`StudioNavRail`] with top cluster, 6 destinations, and theme button.
pub fn paint_nav_rail(
    painter: &egui::Painter,
    rect: Rect,
    rail: &StudioNavRail,
    frame: &PaintFrame<'_>,
) {
    let p = &frame.styled.theme.palette;
    painter.rect(
        rect,
        CornerRadius::same(24),
        to_color32(ThemeColor::from_lab(p.surface_container), 1.0),
        Stroke::new(
            1.0,
            to_color32(ThemeColor::from_lab(p.outline_variant), 1.0),
        ),
        StrokeKind::Inside,
    );
    paint_rail_top_cluster(painter, rect, rail.shell.virtual_camera_enabled, p);
    paint_all_rail_dests(painter, rect, rail.shell.route.destination(), frame);
    paint_rail_theme_toggle(painter, rect, p);
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Shape, Vec2};
    use vstrem_domain::{NavDestination, RailShellState, StudioRoute};
    use vstrem_ui_layout::{LayoutNode, StudioNavRail, WidgetId};

    use super::paint_nav_rail;
    use crate::ui_painter::events::run_headless_paint;
    use crate::ui_painter::nav_rail_slots::rail_dest_count;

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
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(88.0, 780.0));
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
        assert!(text_count >= rail_dest_count());
        assert!(
            shapes_live
                .iter()
                .filter(|s| matches!(s, Shape::Rect(_)))
                .count()
                >= 5
        );
        assert_ne!(
            format!("{shapes_live:?}"),
            format!("{shapes_face:?}"),
            "changing active route and virtual camera must alter painted shapes"
        );
        Ok(())
    }
}
