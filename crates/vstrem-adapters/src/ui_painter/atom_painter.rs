//! Material Design 3 Expressive atom painters (Buttons, Switches, Chips, and media dispatch).

use vstrem_ui_layout::{self as layout, LayoutNode, WidgetId};

use super::atom_controls::{SwitchDraw, paint_comparator, paint_switch};
use super::atom_icons::{corner_radius_for, draw_focus_halo, draw_vector_icon, paint_icon_button};
use super::atom_media_painter::{MediaAtomCtx, paint_media_atom};
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::m3_badges_chips::paint_material_chip;

struct AtomCtx<'a> {
    painter: &'a egui::Painter,
    rect: egui::Rect,
    style: &'a vstrem_ui_theme::ResolvedWidgetStyle,
    palette: &'a vstrem_tokens::ThemePalette,
}

fn paint_decorator_button(ctx: &AtomCtx<'_>, btn: &layout::DecoratorButton, label: &str) {
    let rounding = corner_radius_for(ctx.rect, ctx.style);
    let fill = to_color32(ctx.style.background, ctx.style.opacity);
    let stroke = ctx.style.border.map_or(egui::Stroke::NONE, |b| {
        egui::Stroke::new(1.5, to_color32(b, ctx.style.opacity))
    });
    ctx.painter
        .rect(ctx.rect, rounding, fill, stroke, egui::StrokeKind::Inside);
    draw_focus_halo(ctx.painter, ctx.rect, rounding, ctx.style);

    let fg = to_color32(ctx.style.foreground, ctx.style.opacity);
    let galley = ctx
        .painter
        .layout_no_wrap(label.to_owned(), egui::FontId::proportional(15.0), fg);
    let start_x = galley
        .size()
        .x
        .mul_add(-0.5, ctx.rect.center().x - 14.0)
        .max(ctx.rect.min.x + 20.0);
    let icon_pos = egui::Pos2::new(start_x + 10.0, ctx.rect.center().y);
    draw_vector_icon(ctx.painter, icon_pos, btn.icon, fg);
    let text_pos = egui::Pos2::new(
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
            paint_icon_button(ctx.painter, ctx.rect, *icon, ctx.style);
        }
        LayoutNode::UnambiguousSwitch(sw) => {
            let thumb_t = frame
                .switch_progress
                .and_then(|m| m.get(&sw.id).copied())
                .unwrap_or(if sw.checked { 1.0 } else { 0.0 });
            paint_switch(
                ctx.painter,
                ctx.rect,
                &SwitchDraw {
                    checked: sw.checked,
                    thumb_t,
                    label: frame.localizer.get(sw.label),
                    style: ctx.style,
                    palette: ctx.palette,
                },
            );
        }
        LayoutNode::ComparatorButton(layout::ComparatorButton { comparator, .. }) => {
            paint_comparator(ctx.painter, ctx.rect, *comparator, ctx.style);
        }
        LayoutNode::MaterialChip(chip) => {
            paint_material_chip(ctx.painter, ctx.rect, chip, frame);
        }
        _ => return false,
    }
    true
}

/// Attempts to paint an M3 Expressive atom or shape-crop decorator; returns `true` if handled.
pub fn try_paint_atom(
    painter: &egui::Painter,
    rect: egui::Rect,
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
    let media = MediaAtomCtx {
        painter,
        rect,
        style,
    };
    paint_control_atom(&ctx, node, frame) || paint_media_atom(&media, node, frame)
}

#[cfg(test)]
mod tests {
    use super::find_node;

    #[test]
    fn locates_control_atom_node_by_id() {
        let btn =
            vstrem_ui_layout::LayoutNode::DecoratorButton(vstrem_ui_layout::DecoratorButton {
                id: vstrem_ui_layout::WidgetId(1),
                label: vstrem_i18n::I18nKey::AtomButtonRole,
                icon: vstrem_ui_layout::IconGlyph::Play,
                variant: vstrem_ui_layout::DecoratorButtonVariant::PrimaryFilled,
                state: vstrem_ui_layout::InteractionState::Pressed,
            });
        assert!(find_node(&btn, vstrem_ui_layout::WidgetId(1)).is_some());
        assert!(find_node(&btn, vstrem_ui_layout::WidgetId(99)).is_none());
    }
}
