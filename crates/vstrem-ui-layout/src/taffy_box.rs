//! `taffy::Style` builder for composited responsive containers (`BoxLayout`, `EdgeInsets`).

use taffy::prelude::*;
use vstrem_tokens::M3eDimensions;

use super::layout_box::{BoxLayout, EdgeInsets, ResponsiveBreakpoint};
use super::roles::{SurfaceRole, WidgetId};
use super::tree::{LayoutNode, StackDirection};

impl BoxParams {
    const fn new(
        id: WidgetId,
        direction: FlexDirection,
        surface: SurfaceRole,
        layout: BoxLayout,
    ) -> Self {
        Self {
            id,
            direction,
            surface,
            width_opt: None,
            grow: false,
            is_shell_root: false,
            layout,
        }
    }
}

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
    params.grow = !params.is_shell_root && (has_workspace_stage(children) || id == WidgetId(5024));
}

fn extract_inspector_card<'a>(
    card: &'a crate::tree::TonalInspectorCard,
    dims: &M3eDimensions,
) -> (BoxParams, &'a [LayoutNode]) {
    let w = if card.compact {
        dims.split_stage.inspector_width_compact
    } else {
        dims.split_stage.inspector_width_standard
    };
    let layout = BoxLayout {
        padding: EdgeInsets::symmetric(dims.spacing.friend_group, 4.0),
        margin: EdgeInsets::ZERO,
        gap: Some(4.0),
        wrap: false,
        responsive: false,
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

/// Parameters for constructing a `taffy` flex container node.
pub struct BoxParams {
    pub id: WidgetId,
    pub direction: FlexDirection,
    pub surface: SurfaceRole,
    pub width_opt: Option<f32>,
    pub grow: bool,
    pub is_shell_root: bool,
    pub layout: BoxLayout,
}

const fn flex_dir(direction: StackDirection) -> FlexDirection {
    match direction {
        StackDirection::Row => FlexDirection::Row,
        StackDirection::Column => FlexDirection::Column,
    }
}

const fn fixed_box_layout(pad: f32, gap: f32) -> BoxLayout {
    BoxLayout {
        padding: EdgeInsets::all(pad),
        margin: EdgeInsets::ZERO,
        gap: Some(gap),
        wrap: false,
        responsive: false,
    }
}

fn insets_to_pad(i: EdgeInsets) -> Rect<LengthPercentage> {
    Rect {
        left: length(i.left),
        right: length(i.right),
        top: length(i.top),
        bottom: length(i.bottom),
    }
}

fn insets_to_margin(i: EdgeInsets) -> Rect<LengthPercentageAuto> {
    Rect {
        left: length(i.left),
        right: length(i.right),
        top: length(i.top),
        bottom: length(i.bottom),
    }
}

/// Viewport and responsive breakpoint context for [`build_box_style`].
#[derive(Clone, Copy)]
pub struct BoxSolveContext {
    pub breakpoint: ResponsiveBreakpoint,
    pub viewport: (f32, f32),
}

/// Builds a `taffy::Style` from [`BoxParams`], [`M3eDimensions`], and [`BoxSolveContext`].
pub fn build_box_style(params: &BoxParams, dims: &M3eDimensions, ctx: BoxSolveContext) -> Style {
    let resolved = params.layout.resolve(dims, ctx.breakpoint);
    let size = if params.is_shell_root {
        Size {
            width: length(ctx.viewport.0),
            height: length(ctx.viewport.1),
        }
    } else {
        Size {
            width: params.width_opt.map_or_else(auto, length),
            height: auto(),
        }
    };
    Style {
        flex_direction: params.direction,
        flex_wrap: if params.layout.wrap {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        flex_grow: if params.grow { 1.0 } else { 0.0 },
        flex_shrink: if params.grow { 1.0 } else { 0.0 },
        align_items: AlignItems::STRETCH,
        align_self: if params.grow {
            Some(AlignSelf::STRETCH)
        } else {
            None
        },
        size,
        min_size: Size {
            width: auto(),
            height: length(dims.split_stage.vr_min_hit_target),
        },
        gap: Size {
            width: length(resolved.gap),
            height: length(resolved.gap),
        },
        padding: insets_to_pad(resolved.padding),
        margin: insets_to_margin(resolved.margin),
        ..Style::default()
    }
}

#[cfg(test)]
mod tests {
    use taffy::FlexWrap;
    use vstrem_tokens::M3eDimensions;

    use super::{BoxParams, build_box_style, fixed_box_layout, flex_dir};
    use crate::layout_box::{BoxLayout, EdgeInsets, ResponsiveBreakpoint};
    use crate::roles::{SurfaceRole, WidgetId};
    use crate::tree::StackDirection;

    #[test]
    fn builds_taffy_style_with_padding_margin_and_wrap() -> Result<(), vstrem_tokens::TokenError> {
        let dims = M3eDimensions::embedded()?;
        let mut params = BoxParams::new(
            WidgetId(1),
            flex_dir(StackDirection::Row),
            SurfaceRole::InspectorCard,
            BoxLayout::default()
                .with_padding(EdgeInsets::all(12.0))
                .with_margin(EdgeInsets::symmetric(8.0, 4.0))
                .with_wrap(true),
        );
        params.width_opt = Some(320.0);
        let ctx = super::BoxSolveContext {
            breakpoint: ResponsiveBreakpoint::Expanded,
            viewport: (1600.0, 1000.0),
        };
        let st = build_box_style(&params, &dims, ctx);
        assert_eq!(st.flex_wrap, FlexWrap::Wrap);
        assert_eq!(st.flex_shrink, 0.0);
        assert_ne!(st.margin.top, taffy::LengthPercentageAuto::length(0.0));
        params.grow = true;
        assert!(build_box_style(&params, &dims, ctx).align_self.is_some());
        assert!(!fixed_box_layout(8.0, 16.0).responsive);
        Ok(())
    }
}
