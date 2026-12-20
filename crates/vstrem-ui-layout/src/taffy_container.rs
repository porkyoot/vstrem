//! Container parameter extraction (`Container`, `Box`, `TonalInspectorCard`) for `taffy`.

use taffy::prelude::FlexDirection;
use vstrem_tokens::M3eDimensions;

use super::layout_box::{BoxLayout, EdgeInsets};
use super::roles::{SurfaceRole, WidgetId};
use super::taffy_box::{BoxParams, fixed_box_layout, flex_dir};
use super::tree::{LayoutNode, StackDirection, TonalInspectorCard};

fn has_nav_rail(children: &[LayoutNode]) -> bool {
    children
        .iter()
        .any(|c| matches!(c, LayoutNode::StudioNavRail(_)))
}

fn has_workspace_stage(children: &[LayoutNode]) -> bool {
    children.iter().any(|c| match c {
        LayoutNode::StageViewportSlot(_) | LayoutNode::KittyCompatibleTuiLogTerminal(_) => true,
        LayoutNode::Box {
            children: nested, ..
        }
        | LayoutNode::Container {
            children: nested, ..
        } => has_workspace_stage(nested),
        _ => false,
    })
}

fn apply_shell_flags(
    params: &mut BoxParams,
    direction: StackDirection,
    id: WidgetId,
    children: &[LayoutNode],
) {
    params.is_shell_root = direction == StackDirection::Row && has_nav_rail(children);
    params.grow = !params.is_shell_root
        && (has_workspace_stage(children) || id == WidgetId(5003) || id == WidgetId(5024));
}

fn extract_inspector_card<'a>(
    card: &'a TonalInspectorCard,
    dims: &M3eDimensions,
) -> (BoxParams, &'a [LayoutNode]) {
    let w = if card.compact {
        dims.split_stage.inspector_width_compact
    } else {
        dims.split_stage.inspector_width_standard
    };
    let layout = BoxLayout {
        padding: EdgeInsets::symmetric(dims.spacing.friend_group, dims.spacing.friend_tight),
        margin: EdgeInsets::ZERO,
        gap: Some(dims.spacing.friend_group),
        wrap: false,
        responsive: false,
        overlay: None,
    };
    let mut params = BoxParams::new(
        card.id,
        FlexDirection::Column,
        SurfaceRole::InspectorCard,
        layout,
    );
    params.width_opt = Some(w);
    (params, &card.children)
}

/// Extracts container [`BoxParams`] and child slice if `node` is a container/box/card.
pub fn extract_container<'a>(
    node: &'a LayoutNode,
    dims: &M3eDimensions,
) -> Option<(BoxParams, &'a [LayoutNode])> {
    match node {
        LayoutNode::Container {
            id,
            direction,
            surface,
            children,
        } => {
            let layout = fixed_box_layout(dims.spacing.friend_tight, dims.spacing.friend_group);
            let mut params = BoxParams::new(*id, flex_dir(*direction), *surface, layout);
            apply_shell_flags(&mut params, *direction, *id, children);
            Some((params, children))
        }
        LayoutNode::Box {
            id,
            direction,
            surface,
            layout,
            children,
        } => {
            let mut params = BoxParams::new(*id, flex_dir(*direction), *surface, *layout);
            apply_shell_flags(&mut params, *direction, *id, children);
            Some((params, children))
        }
        LayoutNode::TonalInspectorCard(card) => Some(extract_inspector_card(card, dims)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::M3eDimensions;

    use super::extract_container;
    use crate::roles::WidgetId;
    use crate::tree::{LayoutNode, TonalInspectorCard};

    #[test]
    fn extracts_inspector_card_compact_and_standard_widths() -> Result<(), vstrem_tokens::TokenError>
    {
        let dims = M3eDimensions::embedded()?;
        let compact = LayoutNode::TonalInspectorCard(TonalInspectorCard {
            id: WidgetId(1),
            title: I18nKey::InspectorCardRole,
            compact: true,
            children: vec![],
        });
        let standard = LayoutNode::TonalInspectorCard(TonalInspectorCard {
            id: WidgetId(2),
            title: I18nKey::InspectorCardRole,
            compact: false,
            children: vec![],
        });
        assert_eq!(
            extract_container(&compact, &dims).and_then(|(p, _)| p.width_opt),
            Some(dims.split_stage.inspector_width_compact)
        );
        assert_eq!(
            extract_container(&standard, &dims).and_then(|(p, _)| p.width_opt),
            Some(dims.split_stage.inspector_width_standard)
        );
        Ok(())
    }
}
