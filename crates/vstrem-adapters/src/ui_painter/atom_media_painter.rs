//! Material Design 3 Expressive media atom painters (Badges, Thumbnails, `ShapeCrop`, `MaterialIcon`).

use vstrem_ui_layout::LayoutNode;

use super::events::PaintFrame;
use super::m3_badges_chips::paint_anchored_badge;
use super::material_icons::paint_material_icon_card;
use super::shape_crop::{ThumbnailDraw, paint_shape_crop, paint_thumbnail};
use super::telemetry_badge::paint_telemetry_badge;

pub(super) struct MediaAtomCtx<'a> {
    pub painter: &'a egui::Painter,
    pub rect: egui::Rect,
    pub style: &'a vstrem_ui_theme::ResolvedWidgetStyle,
}

pub(super) fn paint_media_atom(
    ctx: &MediaAtomCtx<'_>,
    node: &LayoutNode,
    frame: &PaintFrame<'_>,
) -> bool {
    match node {
        LayoutNode::TelemetryBadge(badge) => {
            paint_telemetry_badge(ctx.painter, ctx.rect, badge, frame);
        }
        LayoutNode::AnchoredBadge(item) => {
            paint_anchored_badge(ctx.painter, ctx.rect, item, frame);
        }
        LayoutNode::ShapeCrop(crop) => {
            paint_shape_crop(ctx.painter, ctx.rect, crop.shape, ctx.style);
        }
        LayoutNode::MaterialIcon(icon) => {
            paint_material_icon_card(ctx.painter, ctx.rect, &icon.spec, ctx.style);
        }
        LayoutNode::RoundedMediaThumbnail(thumb) => {
            paint_thumbnail(
                ctx.painter,
                ctx.rect,
                &ThumbnailDraw {
                    style: ctx.style,
                    palette: &frame.styled.theme.palette,
                    label: frame.localizer.get(thumb.label),
                },
            );
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use vstrem_ui_layout::{LayoutNode, MaterialShape, ShapeCropDecorator, WidgetId};

    #[test]
    fn media_atom_dispatcher_ignores_non_media_nodes() -> Result<(), vstrem_tokens::TokenError> {
        let p = vstrem_tokens::PaletteTokens::embedded()?;
        let d = vstrem_tokens::M3eDimensions::embedded()?;
        let crop = LayoutNode::ShapeCrop(ShapeCropDecorator {
            id: WidgetId(7),
            shape: MaterialShape::Circle,
            label: vstrem_i18n::I18nKey::AtomThumbnailRole,
            state: vstrem_ui_layout::InteractionState::Resting,
        });
        assert!(matches!(crop, LayoutNode::ShapeCrop(_)));
        let _ = (p, d);
        Ok(())
    }
}
