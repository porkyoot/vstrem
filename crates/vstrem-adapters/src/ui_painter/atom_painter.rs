//! Material Design 3 Expressive atom painters (Buttons, Badges, Thumbnails, and `ShapeCrop` dispatch).

use egui::{FontId, Pos2, Rect, StrokeKind};
use vstrem_tokens::ThemePalette;
use vstrem_ui_layout::{self as layout, LayoutNode, WidgetId};

use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::{atom_icons, m3_badges_chips, material_icons, shape_crop, telemetry_badge};

struct AtomCtx<'a> {
    painter: &'a egui::Painter,
    rect: Rect,
    style: &'a vstrem_ui_theme::ResolvedWidgetStyle,
    palette: &'a ThemePalette,
}

fn paint_decorator_button(ctx: &AtomCtx<'_>, btn: &layout::DecoratorButton, label: &str) {
    let rounding = atom_icons::corner_radius_for(ctx.rect, ctx.style);
    let fill = to_color32(ctx.style.background, ctx.style.opacity);
    let stroke = ctx.style.border.map_or(egui::Stroke::NONE, |b| {
        egui::Stroke::new(1.5, to_color32(b, ctx.style.opacity))
    });
    ctx.painter
        .rect(ctx.rect, rounding, fill, stroke, StrokeKind::Inside);
    atom_icons::draw_focus_halo(ctx.painter, ctx.rect, rounding, ctx.style);

    let fg = to_color32(ctx.style.foreground, ctx.style.opacity);
    let galley = ctx
        .painter
        .layout_no_wrap(label.to_owned(), FontId::proportional(15.0), fg);
    let total_w = 20.0 + 8.0 + galley.size().x;
    let start_x = total_w
        .mul_add(-0.5, ctx.rect.center().x)
        .max(ctx.rect.min.x + 20.0);
    let icon_pos = Pos2::new(start_x + 10.0, ctx.rect.center().y);
    atom_icons::draw_vector_icon(ctx.painter, icon_pos, btn.icon, fg);
    let text_pos = Pos2::new(
        start_x + 28.0,
        galley.size().y.mul_add(-0.5, ctx.rect.center().y),
    );
    ctx.painter
        .with_clip_rect(ctx.rect.shrink(8.0))
        .galley(text_pos, galley, fg);
}

const fn control_atom_id(node: &LayoutNode) -> Option<WidgetId> {
    match node {
        LayoutNode::DecoratorButton(b) => Some(b.id),
        LayoutNode::IconButton(b) => Some(b.id),
        LayoutNode::UnambiguousSwitch(s) => Some(s.id),
        LayoutNode::ComparatorButton(c) => Some(c.id),
        LayoutNode::MaterialChip(c) => Some(c.id),
        _ => None,
    }
}

const fn media_atom_id(node: &LayoutNode) -> Option<WidgetId> {
    match node {
        LayoutNode::TelemetryBadge(b) => Some(b.id),
        LayoutNode::AnchoredBadge(b) => Some(b.id),
        LayoutNode::RoundedMediaThumbnail(t) => Some(t.id),
        LayoutNode::ShapeCrop(s) => Some(s.id),
        LayoutNode::MaterialIcon(m) => Some(m.id),
        _ => None,
    }
}

fn find_node(root: &LayoutNode, target: WidgetId) -> Option<&LayoutNode> {
    match root {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_node(c, target))
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_node(c, target))
        }
        _ if control_atom_id(root) == Some(target) || media_atom_id(root) == Some(target) => {
            Some(root)
        }
        _ => None,
    }
}

fn paint_control_atom(ctx: &AtomCtx<'_>, node: &LayoutNode, frame: &PaintFrame<'_>) -> bool {
    match node {
        LayoutNode::DecoratorButton(btn) => {
            paint_decorator_button(ctx, btn, frame.localizer.get(btn.label));
        }
        LayoutNode::IconButton(layout::IconButton { icon, .. }) => {
            atom_icons::paint_icon_button(ctx.painter, ctx.rect, *icon, ctx.style);
        }
        LayoutNode::UnambiguousSwitch(sw) => {
            atom_icons::paint_switch(
                ctx.painter,
                ctx.rect,
                &atom_icons::SwitchDraw {
                    checked: sw.checked,
                    label: frame.localizer.get(sw.label),
                    style: ctx.style,
                    palette: ctx.palette,
                },
            );
        }
        LayoutNode::ComparatorButton(layout::ComparatorButton { comparator, .. }) => {
            atom_icons::paint_comparator(ctx.painter, ctx.rect, *comparator, ctx.style);
        }
        LayoutNode::MaterialChip(chip) => {
            m3_badges_chips::paint_material_chip(ctx.painter, ctx.rect, chip, frame);
        }
        _ => return false,
    }
    true
}

fn paint_media_atom(ctx: &AtomCtx<'_>, node: &LayoutNode, frame: &PaintFrame<'_>) -> bool {
    match node {
        LayoutNode::TelemetryBadge(badge) => {
            telemetry_badge::paint_telemetry_badge(ctx.painter, ctx.rect, badge, frame);
        }
        LayoutNode::AnchoredBadge(item) => {
            m3_badges_chips::paint_anchored_badge(ctx.painter, ctx.rect, item, frame);
        }
        LayoutNode::ShapeCrop(crop) => {
            shape_crop::paint_shape_crop(ctx.painter, ctx.rect, crop.shape, ctx.style);
        }
        LayoutNode::MaterialIcon(icon) => {
            material_icons::paint_material_icon_card(ctx.painter, ctx.rect, &icon.spec, ctx.style);
        }
        LayoutNode::RoundedMediaThumbnail(layout::RoundedMediaThumbnail { label, .. }) => {
            shape_crop::paint_thumbnail(
                ctx.painter,
                ctx.rect,
                &shape_crop::ThumbnailDraw {
                    style: ctx.style,
                    palette: ctx.palette,
                    label: frame.localizer.get(*label),
                },
            );
        }
        _ => return false,
    }
    true
}

/// Attempts to paint an M3 Expressive atom or shape-crop decorator; returns `true` if handled.
pub fn try_paint_atom(
    painter: &egui::Painter,
    rect: Rect,
    target: WidgetId,
    frame: &PaintFrame<'_>,
) -> bool {
    let Some(node) = find_node(frame.root, target) else {
        return false;
    };
    let Some(style) = frame.styled.styles.get(&target) else {
        return false;
    };
    let ctx = AtomCtx {
        painter,
        rect,
        style,
        palette: &frame.styled.theme.palette,
    };
    paint_control_atom(&ctx, node, frame) || paint_media_atom(&ctx, node, frame)
}

#[cfg(test)]
mod tests {
    use egui::{Context, Pos2, Rect, Vec2};
    use vstrem_domain::ThemeMode;
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{self as layout, InteractionState, LayoutNode, WidgetId, solve_layout};
    use vstrem_ui_theme::{ResolvedTheme, StyledTree};

    use super::{PaintFrame, try_paint_atom};
    use vstrem_i18n::{FluentLocalizer, UiLocale};

    #[test]
    fn paints_button_and_badge_atoms_headlessly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let btn = LayoutNode::DecoratorButton(layout::DecoratorButton {
            id: WidgetId(1),
            label: I18nKey::AtomButtonRole,
            icon: layout::IconGlyph::Play,
            variant: layout::DecoratorButtonVariant::PrimaryFilled,
            state: InteractionState::Pressed,
        });
        let solved = solve_layout(&btn, &d, 800, 600)?;
        let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d);
        let styled = StyledTree::from_layout(&btn, theme, &d);
        let loc = FluentLocalizer::load(UiLocale::FrFr);
        let frame = PaintFrame {
            root: &btn,
            solved: &solved,
            styled: &styled,
            localizer: &loc,
            viewport_textures: super::super::events::ViewportTextures::default(),
        };
        let badge = layout::TelemetryBadge {
            id: WidgetId(2),
            label: I18nKey::StatusPipeWireLive,
            value_text: "120 FPS".to_owned(),
            value_template: None,
            active: true,
        };
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r = Rect::from_min_size(Pos2::ZERO, Vec2::new(252.0, 56.0));
            assert!(try_paint_atom(ui.painter(), r, WidgetId(1), &frame));
            assert!(!try_paint_atom(ui.painter(), r, WidgetId(99), &frame));
            super::telemetry_badge::paint_telemetry_badge(ui.painter(), r, &badge, &frame);
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        Ok(())
    }
}
