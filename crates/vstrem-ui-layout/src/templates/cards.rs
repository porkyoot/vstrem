//! Semantic module-card, 2x2 grid, floating-pod, and media/badge builders for `pages/`.

use vstrem_i18n::I18nKey;

use crate::atoms::{
    LocalizedTemplate, M3ChipKind, MaterialChip, RoundedMediaThumbnail, TelemetryBadge,
};
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::roles::{IconGlyph, InteractionState, MediaAspect, SurfaceRole, WidgetId};
use crate::tree::{LayoutNode, StackDirection};

/// Declarative specification for a `RoundedMediaThumbnail` inside a `2x2` grid.
#[derive(Clone, Copy)]
pub struct ThumbSpec {
    /// Stable widget identifier.
    pub id: u64,
    /// Localized label key.
    pub label: I18nKey,
    /// Thumbnail aspect ratio (`1:1` or `16:9`).
    pub aspect: MediaAspect,
    /// Optional status pill badge key.
    pub badge: Option<I18nKey>,
    /// Interaction state.
    pub state: InteractionState,
}

/// Wraps `children` in a nested `#0d404e` module card column inside `CollapsibleSupportingInspector`.
#[must_use]
pub fn tonal_module_card(id: u64, children: Vec<LayoutNode>) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(id),
        direction: StackDirection::Column,
        surface: SurfaceRole::InspectorCard,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(6.0)
            .with_responsive(false),
        children,
    }
}

/// Arranges 4 items into an explicit 2x2 grid (`Column` of two `Row`s of 2 items).
#[must_use]
pub fn grid_2x2(
    grid_id: u64,
    row_ids: [u64; 2],
    surface: SurfaceRole,
    items: [LayoutNode; 4],
) -> LayoutNode {
    let [a, b, c, d] = items;
    let make_row = |id, pair| LayoutNode::Box {
        id: WidgetId(id),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(8.0)
            .with_responsive(false),
        children: pair,
    };
    LayoutNode::Box {
        id: WidgetId(grid_id),
        direction: StackDirection::Column,
        surface,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(8.0)
            .with_responsive(false),
        children: vec![
            make_row(row_ids[0], vec![a, b]),
            make_row(row_ids[1], vec![c, d]),
        ],
    }
}

/// Wraps `children` in a `Z1` floating HUD pod column (`SurfaceRole::FloatingToolbar`).
#[must_use]
pub fn floating_pod_col(id: u64, children: Vec<LayoutNode>) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(id),
        direction: StackDirection::Column,
        surface: SurfaceRole::FloatingToolbar,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::all(8.0))
            .with_gap(8.0)
            .with_responsive(false),
        children,
    }
}

/// Wraps `children` in a compact `Z1` horizontal floating HUD pod (`padding: 12px 16px`, `gap: 12px`).
#[must_use]
pub fn floating_pod_row(id: u64, children: Vec<LayoutNode>) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(id),
        direction: StackDirection::Row,
        surface: SurfaceRole::FloatingToolbar,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(16.0, 12.0))
            .with_gap(12.0)
            .with_responsive(false),
        children,
    }
}

/// Builds a `RoundedMediaThumbnail` node from [`ThumbSpec`].
#[must_use]
pub const fn media_thumb(spec: ThumbSpec) -> LayoutNode {
    LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
        id: WidgetId(spec.id),
        label: spec.label,
        aspect: spec.aspect,
        badge: spec.badge,
        state: spec.state,
    })
}

/// Builds a `TelemetryBadge` using a localized Fluent template with named arguments.
#[must_use]
pub fn templated_badge(
    id: u64,
    label: I18nKey,
    template: I18nKey,
    args: &[(&'static str, &str)],
) -> LayoutNode {
    LayoutNode::TelemetryBadge(TelemetryBadge {
        id: WidgetId(id),
        label,
        value_text: String::new(),
        value_template: Some(LocalizedTemplate::new(template, args)),
        active: true,
    })
}

/// Builds a `MaterialChip` assist action atom (no filter checkmark reserve).
#[must_use]
pub const fn assist_chip(id: u64, label: I18nKey, icon: Option<IconGlyph>) -> LayoutNode {
    LayoutNode::MaterialChip(MaterialChip {
        id: WidgetId(id),
        label,
        icon,
        kind: M3ChipKind::Assist,
        selected: false,
        state: InteractionState::Resting,
    })
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::I18nKey;

    use super::{
        ThumbSpec, assist_chip, floating_pod_col, floating_pod_row, grid_2x2, media_thumb,
        templated_badge, tonal_module_card,
    };
    use crate::roles::{InteractionState, MediaAspect, SurfaceRole};
    use crate::tree::LayoutNode;

    #[test]
    fn builds_grid_and_tonal_card() {
        let thumb = |id| {
            media_thumb(ThumbSpec {
                id,
                label: I18nKey::NavAvatar,
                aspect: MediaAspect::Square1x1,
                badge: None,
                state: InteractionState::Resting,
            })
        };
        let grid = grid_2x2(
            1,
            [2, 3],
            SurfaceRole::InspectorCard,
            [thumb(4), thumb(5), thumb(6), thumb(7)],
        );
        assert!(matches!(&grid, LayoutNode::Box { children, .. } if children.len() == 2));
        let card = tonal_module_card(10, vec![grid]);
        assert!(matches!(
            card,
            LayoutNode::Box {
                surface: SurfaceRole::InspectorCard,
                ..
            }
        ));
    }

    #[test]
    fn builds_floating_pod_badge_and_assist_chip() {
        let col = floating_pod_col(11, vec![]);
        assert!(matches!(
            col,
            LayoutNode::Box {
                surface: SurfaceRole::FloatingToolbar,
                ..
            }
        ));
        let row = floating_pod_row(12, vec![]);
        assert!(matches!(
            row,
            LayoutNode::Box {
                direction: super::StackDirection::Row,
                surface: SurfaceRole::FloatingToolbar,
                layout,
                ..
            } if !layout.responsive && layout.gap == Some(12.0)
        ));
        let b = templated_badge(13, I18nKey::NavLive, I18nKey::NavLive, &[("k", "v")]);
        assert!(matches!(b, LayoutNode::TelemetryBadge(tb) if tb.value_template.is_some()));
        let chip = assist_chip(16, I18nKey::NavLive, None);
        assert!(matches!(chip, LayoutNode::MaterialChip(c) if !c.selected));
    }
}
