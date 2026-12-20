//! Composed slider molecule rendering; labels and values remain outside every track.

use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Vec2};
use vstrem_ui_layout::{LayoutNode, NotchSpec, SliderKind, SliderMolecule, WidgetId};
use vstrem_ui_theme::ThemeColor;

use super::atom_icons::draw_vector_icon;
use super::box_painter::to_color32;
use super::events::PaintFrame;
use super::slider_ghost::{GhostSpec, paint_ghost};
use super::slider_tracks::{HorizontalSpec, header, horizontal};
use super::slider_vertical::vertical;

struct DrawCtx<'a> {
    painter: &'a egui::Painter,
    rect: Rect,
    frame: &'a PaintFrame<'a>,
}

impl DrawCtx<'_> {
    const fn palette(&self) -> &vstrem_tokens::ThemePalette {
        let styled = self.frame.styled;
        &styled.theme.palette
    }
}

fn slider_node(root: &LayoutNode, id: WidgetId) -> Option<&SliderMolecule> {
    match root {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|child| slider_node(child, id))
        }
        LayoutNode::TonalInspectorCard(card) => card
            .children
            .iter()
            .find_map(|child| slider_node(child, id)),
        LayoutNode::Slider(slider) if slider.id == id => Some(slider),
        _ => None,
    }
}

fn notched(ctx: &DrawCtx<'_>, selected: usize, count: usize) {
    let p = ctx.palette();
    let x0 = ctx.rect.min.x + 18.0;
    let width = (ctx.rect.width() - 36.0).max(1.0);
    let y = ctx.rect.min.y + 30.0;
    let rail = Rect::from_center_size(
        Pos2::new(ctx.rect.center().x, y),
        Vec2::new(width + 12.0, 22.0),
    );
    ctx.painter.rect_filled(
        rail,
        CornerRadius::same(14),
        to_color32(ThemeColor::from_lab(p.surface_container_high), 1.0),
    );
    let denom = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(1)).max(1.0);
    for index in 0..count {
        let t = if count > 1 {
            f32::from(u16::try_from(index).unwrap_or(0)) / denom
        } else {
            0.5
        };
        let x = width.mul_add(t, x0);
        let col = if index == selected {
            p.primary
        } else {
            p.outline
        };
        ctx.painter.circle_filled(
            Pos2::new(x, y),
            if index == selected { 8.0 } else { 3.5 },
            to_color32(ThemeColor::from_lab(col), 1.0),
        );
    }
}

fn paint_discrete(ctx: &DrawCtx<'_>, label: &str, selected: usize, notches: &[NotchSpec]) {
    notched(ctx, selected, notches.len());
    header(ctx.painter, ctx.rect, label, ctx.frame);
    let p = ctx.palette();
    let denom = f32::from(u16::try_from(notches.len().saturating_sub(1)).unwrap_or(1)).max(1.0);
    for (index, notch) in notches.iter().enumerate() {
        let t = if notches.len() > 1 {
            f32::from(u16::try_from(index).unwrap_or(0)) / denom
        } else {
            0.5
        };
        let x = (ctx.rect.width() - 36.0).mul_add(t, ctx.rect.min.x + 18.0);
        draw_vector_icon(
            ctx.painter,
            Pos2::new(x, ctx.rect.min.y + 50.0),
            notch.icon,
            to_color32(ThemeColor::from_lab(p.on_surface_variant), 1.0),
        );
        let (tx, align) = if notches.len() > 1 && index == 0 {
            ((x - 14.0).max(ctx.rect.min.x + 4.0), Align2::LEFT_CENTER)
        } else if notches.len() > 1 && index + 1 == notches.len() {
            ((x + 14.0).min(ctx.rect.max.x - 4.0), Align2::RIGHT_CENTER)
        } else {
            (x, Align2::CENTER_CENTER)
        };
        ctx.painter.with_clip_rect(ctx.rect).text(
            Pos2::new(tx, ctx.rect.min.y + 66.0),
            align,
            ctx.frame.localizer.get(notch.caption),
            FontId::proportional(11.0),
            to_color32(ThemeColor::from_lab(p.on_surface), 1.0),
        );
    }
}

/// Paints a composed slider molecule in the resolved control bounds.
pub fn paint_slider(
    painter: &egui::Painter,
    rect: Rect,
    id: WidgetId,
    frame: &PaintFrame<'_>,
) -> bool {
    let Some(slider) = slider_node(frame.root, id) else {
        return false;
    };
    let ctx = DrawCtx {
        painter,
        rect,
        frame,
    };
    let label = frame.localizer.get(slider.label);
    match &slider.kind {
        SliderKind::VrStepperHorizontal { value } => {
            horizontal(
                painter,
                rect,
                HorizontalSpec {
                    label,
                    value: value.get(),
                },
                frame,
            );
        }
        SliderKind::VrStepperVertical { value } => vertical(painter, rect, value.get(), frame),
        SliderKind::DiscreteNotchedIcon {
            selected_index,
            notches,
        } => paint_discrete(&ctx, label, *selected_index, notches),
        SliderKind::GhostThresholdComparator { live_value, rule } => paint_ghost(
            painter,
            rect,
            GhostSpec {
                live: live_value.get(),
                threshold: rule.threshold.get(),
                comparator: rule.comparator,
                label,
            },
            frame,
        ),
    }
    true
}

#[cfg(test)]
mod tests {
    use vstrem_domain::UnitFloat;
    use vstrem_i18n::I18nKey;
    use vstrem_ui_layout::{LayoutNode, SliderKind, SliderMolecule, WidgetId};

    use super::slider_node;

    #[test]
    fn finds_slider_node_inside_container() {
        let slider = LayoutNode::Slider(SliderMolecule::new(
            WidgetId(42),
            I18nKey::SliderValueRole,
            SliderKind::VrStepperHorizontal {
                value: UnitFloat::clamped(0.5),
            },
        ));
        assert!(slider_node(&slider, WidgetId(42)).is_some());
        assert!(slider_node(&slider, WidgetId(99)).is_none());
    }
}
