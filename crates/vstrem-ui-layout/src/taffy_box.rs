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
            layout,
        }
    }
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
            Some((
                BoxParams::new(*id, flex_dir(*direction), *surface, layout),
                children,
            ))
        }
        LayoutNode::Box {
            id,
            direction,
            surface,
            layout,
            children,
        } => Some((
            BoxParams::new(*id, flex_dir(*direction), *surface, *layout),
            children,
        )),
        LayoutNode::TonalInspectorCard(card) => {
            let w = if card.compact {
                dims.split_stage.inspector_width_compact
            } else {
                dims.split_stage.inspector_width_standard
            };
            let layout = fixed_box_layout(dims.spacing.friend_group, dims.spacing.friend_group);
            let mut params = BoxParams::new(
                card.id,
                FlexDirection::Column,
                SurfaceRole::InspectorCard,
                layout,
            );
            params.width_opt = Some(w);
            Some((params, &card.children))
        }
        _ => None,
    }
}

/// Parameters for constructing a `taffy` flex container node.
pub struct BoxParams {
    pub id: WidgetId,
    pub direction: FlexDirection,
    pub surface: SurfaceRole,
    pub width_opt: Option<f32>,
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

fn insets_to_pad(insets: EdgeInsets) -> Rect<LengthPercentage> {
    Rect {
        left: length(insets.left),
        right: length(insets.right),
        top: length(insets.top),
        bottom: length(insets.bottom),
    }
}

fn insets_to_margin(insets: EdgeInsets) -> Rect<LengthPercentageAuto> {
    Rect {
        left: length(insets.left),
        right: length(insets.right),
        top: length(insets.top),
        bottom: length(insets.bottom),
    }
}

/// Builds a `taffy::Style` from [`BoxParams`], [`M3eDimensions`], and [`ResponsiveBreakpoint`].
pub fn build_box_style(
    params: &BoxParams,
    dims: &M3eDimensions,
    breakpoint: ResponsiveBreakpoint,
) -> Style {
    let resolved = params.layout.resolve(dims, breakpoint);
    Style {
        flex_direction: params.direction,
        flex_wrap: if params.layout.wrap {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        size: Size {
            width: params.width_opt.map_or_else(auto, length),
            height: auto(),
        },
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
        let params = BoxParams {
            id: WidgetId(1),
            direction: flex_dir(StackDirection::Row),
            surface: SurfaceRole::InspectorCard,
            width_opt: Some(320.0),
            layout: BoxLayout::default()
                .with_padding(EdgeInsets::all(12.0))
                .with_margin(EdgeInsets::symmetric(8.0, 4.0))
                .with_wrap(true),
        };
        let style = build_box_style(&params, &dims, ResponsiveBreakpoint::Expanded);
        assert_eq!(style.flex_wrap, FlexWrap::Wrap);
        assert!(!fixed_box_layout(8.0, 16.0).responsive);
        Ok(())
    }
}
