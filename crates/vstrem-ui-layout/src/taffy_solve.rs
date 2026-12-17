//! Pure `taffy` layout solver deriving all dimensions strictly from `M3eDimensions`.

use std::collections::BTreeMap;

use taffy::prelude::*;
use vstrem_domain::I18nKey;
use vstrem_tokens::M3eDimensions;

use super::roles::{ControlBounds, WidgetId};
use super::taffy_specs::{
    LeafSpec, SolvedLayout, dim_to_f32, spec_atom, spec_molecule, spec_organism,
};
use super::tree::{LayoutError, LayoutNode, StackDirection};

#[derive(Clone, Copy)]
struct LeafMeta {
    widget_id: WidgetId,
    min_hit_height: f32,
    label: I18nKey,
}

struct SolverCtx<'a> {
    tree: TaffyTree<()>,
    meta_map: BTreeMap<u64, LeafMeta>,
    controls: Vec<ControlBounds>,
    dims: &'a M3eDimensions,
}

/// Solves a [`LayoutNode`] tree using `taffy` and [`M3eDimensions`].
///
/// # Errors
///
/// Returns [`LayoutError::InvalidViewport`] if `viewport_w == 0 || viewport_h == 0`,
/// or [`LayoutError::Taffy`] if `taffy` fails to build or compute the layout.
pub fn solve_layout(
    root: &LayoutNode,
    dims: &M3eDimensions,
    viewport_w: u32,
    viewport_h: u32,
) -> Result<SolvedLayout, LayoutError> {
    if viewport_w == 0 || viewport_h == 0 {
        return Err(LayoutError::InvalidViewport {
            width: viewport_w,
            height: viewport_h,
        });
    }
    let mut ctx = SolverCtx {
        tree: TaffyTree::new(),
        meta_map: BTreeMap::new(),
        controls: Vec::new(),
        dims,
    };
    let root_id = build_node(&mut ctx, root)?;
    let avail = Size {
        width: AvailableSpace::Definite(dim_to_f32(viewport_w)),
        height: AvailableSpace::Definite(dim_to_f32(viewport_h)),
    };
    ctx.tree
        .compute_layout(root_id, avail)
        .map_err(|e| LayoutError::Taffy(format!("{e:?}")))?;
    let root_size = ctx
        .tree
        .layout(root_id)
        .map(|l| (l.size.width, l.size.height))
        .map_err(|e| LayoutError::Taffy(format!("{e:?}")))?;
    collect_abs(&mut ctx, root_id, (0.0, 0.0))?;
    Ok(SolvedLayout {
        root_size,
        controls: ctx.controls,
    })
}

fn collect_abs(
    ctx: &mut SolverCtx<'_>,
    node_id: NodeId,
    origin: (f32, f32),
) -> Result<(), LayoutError> {
    let layout = ctx
        .tree
        .layout(node_id)
        .map_err(|e| LayoutError::Taffy(format!("{e:?}")))?;
    let (abs_x, abs_y) = (origin.0 + layout.location.x, origin.1 + layout.location.y);
    if let Some(meta) = ctx.meta_map.get(&u64::from(node_id)) {
        ctx.controls.push(ControlBounds {
            id: meta.widget_id,
            x: abs_x,
            y: abs_y,
            width: layout.size.width,
            height: layout.size.height,
            min_hit_height: meta.min_hit_height,
            label: meta.label,
        });
    }
    let children = ctx
        .tree
        .children(node_id)
        .map_err(|e| LayoutError::Taffy(format!("{e:?}")))?;
    for child in children {
        collect_abs(ctx, child, (abs_x, abs_y))?;
    }
    Ok(())
}

fn push_leaf(ctx: &mut SolverCtx<'_>, spec: LeafSpec) -> Result<NodeId, LayoutError> {
    let style = Style {
        size: Size {
            width: length(spec.width),
            height: length(spec.height),
        },
        ..Style::default()
    };
    let taffy_id = ctx
        .tree
        .new_leaf(style)
        .map_err(|e| LayoutError::Taffy(format!("{e:?}")))?;
    let meta = LeafMeta {
        widget_id: spec.id,
        min_hit_height: spec.min_hit_height,
        label: spec.label,
    };
    ctx.meta_map.insert(u64::from(taffy_id), meta);
    Ok(taffy_id)
}

fn build_children(
    ctx: &mut SolverCtx<'_>,
    children: &[LayoutNode],
) -> Result<Vec<NodeId>, LayoutError> {
    children.iter().map(|c| build_node(ctx, c)).collect()
}

fn build_flex(
    ctx: &mut SolverCtx<'_>,
    flex_direction: FlexDirection,
    width_opt: Option<f32>,
    children: &[LayoutNode],
) -> Result<NodeId, LayoutError> {
    let ids = build_children(ctx, children)?;
    let gap = ctx.dims.spacing.friend_group;
    let pad = if width_opt.is_none() {
        ctx.dims.spacing.friend_tight
    } else {
        gap
    };
    let padding = Rect {
        left: length(pad),
        right: length(pad),
        top: length(pad),
        bottom: length(pad),
    };
    let style = Style {
        flex_direction,
        size: Size {
            width: width_opt.map_or_else(auto, length),
            height: auto(),
        },
        min_size: Size {
            width: auto(),
            height: length(ctx.dims.split_stage.vr_min_hit_target),
        },
        gap: Size {
            width: length(gap),
            height: length(gap),
        },
        padding,
        ..Style::default()
    };
    ctx.tree
        .new_with_children(style, &ids)
        .map_err(|e| LayoutError::Taffy(format!("{e:?}")))
}

fn build_node(ctx: &mut SolverCtx<'_>, node: &LayoutNode) -> Result<NodeId, LayoutError> {
    match node {
        LayoutNode::Container {
            direction,
            children,
            ..
        } => {
            let dir = match direction {
                StackDirection::Row => FlexDirection::Row,
                StackDirection::Column => FlexDirection::Column,
            };
            build_flex(ctx, dir, None, children)
        }
        LayoutNode::TonalInspectorCard(card) => {
            let w = if card.compact {
                ctx.dims.split_stage.inspector_width_compact
            } else {
                ctx.dims.split_stage.inspector_width_standard
            };
            build_flex(ctx, FlexDirection::Column, Some(w), &card.children)
        }
        _ => {
            let hit = ctx.dims.split_stage.vr_min_hit_target;
            let spec = spec_atom(node, hit)
                .or_else(|| spec_molecule(node, hit))
                .or_else(|| spec_organism(node, ctx.dims))
                .ok_or(LayoutError::InvalidNode("unhandled layout node"))?;
            push_leaf(ctx, spec)
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::I18nKey;
    use vstrem_tokens::M3eDimensions;

    use super::super::atoms::IconButton;
    use super::super::roles::{IconGlyph, InteractionState, WidgetId};
    use super::super::tree::{LayoutError, LayoutNode};
    use super::solve_layout;

    #[test]
    fn solves_single_icon_button_with_vr_minimum_size() -> Result<(), Box<dyn std::error::Error>> {
        let dims = M3eDimensions::embedded()?;
        let node = LayoutNode::IconButton(IconButton {
            id: WidgetId(99),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: InteractionState::Resting,
        });
        assert_eq!(
            solve_layout(&node, &dims, 0, 100),
            Err(LayoutError::InvalidViewport {
                width: 0,
                height: 100
            })
        );
        let solved = solve_layout(&node, &dims, 800, 600)?;
        assert_eq!(solved.controls.len(), 1);
        assert!(solved.controls[0].width >= 56.0 && solved.controls[0].height >= 56.0);
        Ok(())
    }
}
