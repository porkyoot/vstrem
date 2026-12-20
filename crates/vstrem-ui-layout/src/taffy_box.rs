//! `taffy::Style` builder for composited responsive containers (`BoxLayout`, `EdgeInsets`).

use taffy::prelude::*;
use vstrem_tokens::M3eDimensions;

use super::layout_box::{BoxLayout, EdgeInsets, ResponsiveBreakpoint};
use super::roles::{SurfaceRole, WidgetId};
use super::tree::StackDirection;

impl BoxParams {
    pub const fn new(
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

pub const fn flex_dir(direction: StackDirection) -> FlexDirection {
    match direction {
        StackDirection::Row => FlexDirection::Row,
        StackDirection::Column => FlexDirection::Column,
    }
}

pub const fn fixed_box_layout(pad: f32, gap: f32) -> BoxLayout {
    BoxLayout {
        padding: EdgeInsets::all(pad),
        margin: EdgeInsets::ZERO,
        gap: Some(gap),
        wrap: false,
        responsive: false,
        overlay: None,
    }
}

/// Viewport and responsive breakpoint context for [`build_box_style`].
#[derive(Clone, Copy)]
pub struct BoxSolveContext {
    pub breakpoint: ResponsiveBreakpoint,
    pub viewport: (f32, f32),
}

fn cross_align(params: &BoxParams) -> AlignItems {
    if params.direction == FlexDirection::Row && params.surface == SurfaceRole::FloatingToolbar {
        AlignItems::CENTER
    } else {
        AlignItems::STRETCH
    }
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
    let mut style = Style {
        position: Position::Relative,
        flex_direction: params.direction,
        flex_wrap: if params.layout.wrap {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        flex_grow: if params.grow { 1.0 } else { 0.0 },
        flex_shrink: if params.grow { 1.0 } else { 0.0 },
        flex_basis: if params.grow { length(0.0) } else { auto() },
        align_items: cross_align(params),
        align_self: params.grow.then_some(AlignSelf::STRETCH),
        size,
        min_size: Size {
            width: if params.grow { length(0.0) } else { auto() },
            height: length(dims.split_stage.vr_min_hit_target),
        },
        gap: Size {
            width: length(resolved.gap),
            height: length(resolved.gap),
        },
        padding: super::taffy_overlay::insets_to_pad(resolved.padding),
        margin: super::taffy_overlay::insets_to_margin(resolved.margin),
        ..Style::default()
    };
    if let Some(anchor) = params.layout.overlay {
        super::taffy_overlay::apply_overlay_style(&mut style, anchor, dims);
    }
    style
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
        assert_eq!(st.align_items, taffy::AlignItems::STRETCH);
        assert_eq!(st.flex_basis, taffy::prelude::auto());
        assert_ne!(st.margin.top, taffy::LengthPercentageAuto::length(0.0));
        params.grow = true;
        let grow_st = build_box_style(&params, &dims, ctx);
        assert!(grow_st.align_self.is_some());
        assert_eq!(grow_st.flex_basis, taffy::prelude::length(0.0));
        assert!(!fixed_box_layout(8.0, 16.0).responsive);
        params.surface = SurfaceRole::FloatingToolbar;
        assert_eq!(
            build_box_style(&params, &dims, ctx).align_items,
            taffy::AlignItems::CENTER
        );
        params.direction = flex_dir(StackDirection::Column);
        assert_eq!(
            build_box_style(&params, &dims, ctx).align_items,
            taffy::AlignItems::STRETCH
        );
        Ok(())
    }
}
