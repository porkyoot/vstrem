//! Pure `taffy` layout solver deriving all dimensions strictly from `M3eDimensions`.

use std::collections::{BTreeMap, BTreeSet};

use taffy::{AvailableSpace, NodeId, TaffyTree};
use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;

use super::{layout_box as lbox, roles, tree, z_layer::ZLayer};

#[derive(Clone, Copy)]
struct LeafMeta {
    widget_id: roles::WidgetId,
    min_hit_height: f32,
    label: I18nKey,
    z_layer: ZLayer,
}

#[derive(Clone, Copy)]
struct SurfaceMeta {
    widget_id: roles::WidgetId,
    surface: roles::SurfaceRole,
    z_layer: ZLayer,
}

struct SolverCtx<'a> {
    tree: TaffyTree<()>,
    meta_map: BTreeMap<u64, LeafMeta>,
    surface_map: BTreeMap<u64, SurfaceMeta>,
    controls: Vec<roles::ControlBounds>,
    surfaces: Vec<super::taffy_specs::SurfaceBounds>,
    anatomy: BTreeMap<roles::WidgetId, BTreeSet<roles::AnatomyPart>>,
    dims: &'a M3eDimensions,
    breakpoint: lbox::ResponsiveBreakpoint,
    viewport: (f32, f32),
}

/// Solves a [`tree::LayoutNode`] tree using `taffy` and [`M3eDimensions`].
///
/// # Errors
///
/// Returns [`tree::LayoutError::InvalidViewport`] if `viewport_w == 0 || viewport_h == 0`,
/// or [`tree::LayoutError::Taffy`] if `taffy` fails to build or compute the layout.
pub fn solve_layout(
    root: &tree::LayoutNode,
    dims: &M3eDimensions,
    viewport_w: u32,
    viewport_h: u32,
) -> Result<super::taffy_specs::SolvedLayout, tree::LayoutError> {
    if viewport_w == 0 || viewport_h == 0 {
        return Err(tree::LayoutError::InvalidViewport {
            width: viewport_w,
            height: viewport_h,
        });
    }
    let mut ctx = SolverCtx {
        tree: TaffyTree::new(),
        meta_map: BTreeMap::new(),
        surface_map: BTreeMap::new(),
        controls: Vec::new(),
        surfaces: Vec::new(),
        anatomy: BTreeMap::new(),
        dims,
        breakpoint: lbox::ResponsiveBreakpoint::from_viewport(viewport_w),
        viewport: (
            super::taffy_specs::dim_to_f32(viewport_w),
            super::taffy_specs::dim_to_f32(viewport_h),
        ),
    };
    let root_id = build_node(&mut ctx, root, ZLayer::Chrome)?;
    let avail = taffy::Size {
        width: AvailableSpace::Definite(super::taffy_specs::dim_to_f32(viewport_w)),
        height: AvailableSpace::Definite(super::taffy_specs::dim_to_f32(viewport_h)),
    };
    ctx.tree
        .compute_layout(root_id, avail)
        .map_err(|e| tree::LayoutError::Taffy(e.to_string()))?;
    let root_size = ctx
        .tree
        .layout(root_id)
        .map(|l| (l.size.width, l.size.height))
        .map_err(|e| tree::LayoutError::Taffy(e.to_string()))?;
    collect_abs(&mut ctx, root_id, (0.0, 0.0))?;
    Ok(super::taffy_specs::SolvedLayout {
        root_size,
        controls: ctx.controls,
        surfaces: ctx.surfaces,
        anatomy: ctx.anatomy,
    })
}

fn collect_abs(
    ctx: &mut SolverCtx<'_>,
    node_id: NodeId,
    origin: (f32, f32),
) -> Result<(), tree::LayoutError> {
    let layout = ctx
        .tree
        .layout(node_id)
        .map_err(|e| tree::LayoutError::Taffy(e.to_string()))?;
    let (abs_x, abs_y) = (origin.0 + layout.location.x, origin.1 + layout.location.y);
    if let Some(surf) = ctx.surface_map.get(&u64::from(node_id)) {
        ctx.surfaces.push(super::taffy_specs::SurfaceBounds {
            id: surf.widget_id,
            surface: surf.surface,
            x: abs_x,
            y: abs_y,
            width: layout.size.width,
            height: layout.size.height,
            z_layer: surf.z_layer,
        });
    }
    if let Some(meta) = ctx.meta_map.get(&u64::from(node_id)) {
        ctx.controls.push(roles::ControlBounds {
            id: meta.widget_id,
            x: abs_x,
            y: abs_y,
            width: layout.size.width,
            height: layout.size.height,
            min_hit_height: meta.min_hit_height,
            label: meta.label,
            z_layer: meta.z_layer,
        });
    }
    let children = ctx
        .tree
        .children(node_id)
        .map_err(|e| tree::LayoutError::Taffy(e.to_string()))?;
    for child in children {
        collect_abs(ctx, child, (abs_x, abs_y))?;
    }
    Ok(())
}

fn register_leaf(
    ctx: &mut SolverCtx<'_>,
    taffy_id: NodeId,
    spec: super::taffy_specs::LeafSpec,
    z_layer: ZLayer,
) {
    let meta = LeafMeta {
        widget_id: spec.id,
        min_hit_height: spec.min_hit_height,
        label: spec.label,
        z_layer,
    };
    ctx.meta_map.insert(u64::from(taffy_id), meta);
}

fn build_box(
    ctx: &mut SolverCtx<'_>,
    params: &super::taffy_box::BoxParams,
    children: &[tree::LayoutNode],
    parent_z: ZLayer,
) -> Result<NodeId, tree::LayoutError> {
    let z_layer = params
        .layout
        .overlay
        .map_or(parent_z, super::z_layer::OverlayAnchor::z_layer);
    let ids: Vec<NodeId> = children
        .iter()
        .map(|c| build_node(ctx, c, z_layer))
        .collect::<Result<_, _>>()?;
    let style = super::taffy_box::build_box_style(
        params,
        ctx.dims,
        super::taffy_box::BoxSolveContext {
            breakpoint: ctx.breakpoint,
            viewport: ctx.viewport,
        },
    );
    let node_id = ctx
        .tree
        .new_with_children(style, &ids)
        .map_err(|e| tree::LayoutError::Taffy(e.to_string()))?;
    if params.surface != roles::SurfaceRole::Canvas {
        ctx.surface_map.insert(
            u64::from(node_id),
            SurfaceMeta {
                widget_id: params.id,
                surface: params.surface,
                z_layer,
            },
        );
    }
    Ok(node_id)
}

fn build_node(
    ctx: &mut SolverCtx<'_>,
    node: &tree::LayoutNode,
    z_layer: ZLayer,
) -> Result<NodeId, tree::LayoutError> {
    if let Some((params, children)) = super::taffy_container::extract_container(node, ctx.dims) {
        return build_box(ctx, &params, children, z_layer);
    }
    let (taffy_id, spec) =
        super::taffy_anatomy::build_leaf_node(&mut ctx.tree, node, ctx.dims, &mut ctx.anatomy)?;
    register_leaf(ctx, taffy_id, spec, z_layer);
    Ok(taffy_id)
}

#[cfg(test)]
mod tests {
    #[test]
    fn solves_single_icon_button_with_vr_minimum_size() -> Result<(), Box<dyn std::error::Error>> {
        let dims = vstrem_tokens::M3eDimensions::embedded()?;
        let node = super::tree::LayoutNode::IconButton(super::super::atoms::IconButton {
            id: super::roles::WidgetId(99),
            label: super::I18nKey::ShellThemeToggle,
            icon: super::super::roles::IconGlyph::ThemeMode,
            state: super::roles::InteractionState::Resting,
        });
        assert_eq!(
            super::solve_layout(&node, &dims, 0, 100),
            Err(super::tree::LayoutError::InvalidViewport {
                width: 0,
                height: 100
            })
        );
        let solved = super::solve_layout(&node, &dims, 800, 600)?;
        assert_eq!(solved.controls.len(), 1);
        assert!(solved.controls[0].width >= 56.0 && solved.controls[0].height >= 56.0);
        Ok(())
    }
}
