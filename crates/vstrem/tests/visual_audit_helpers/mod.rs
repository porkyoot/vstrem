//! Helpers for 14-screen E2E bounding-box and `egui::ClippedShape` clipping verification.

use egui::{Context, Pos2, RawInput, Rect, Vec2 as EguiVec2};
use glam::Vec2;
use vstrem::actor::HeadlessActor;
use vstrem::studio_screen::{build_actor_studio_tree, load_studio_tokens};
use vstrem_adapters::ui_painter::{
    FluentLocalizer, PaintFrame, UiLocale, ViewportTextures, compute_segmented_rects,
    configure_recursive_fonts, paint_styled_region,
};
use vstrem_domain::{
    AmbianceSubView, AvatarSubView, FaceSubView, PropsFxSubView, StudioRoute, ThemeMode,
};
use vstrem_ui_layout::{
    ControlBounds, LayoutNode, SolvedLayout, WidgetId, solve_layout,
    storybook::{StrictAuditConfig, StrictAuditInput, audit_layout, audit_layout_strict},
};
use vstrem_ui_theme::{ResolvedTheme, StyledTree};

pub const ALL_STUDIO_ROUTES: [StudioRoute; 14] = [
    StudioRoute::LiveStudio,
    StudioRoute::Avatar(AvatarSubView::Library),
    StudioRoute::Avatar(AvatarSubView::OscKalman),
    StudioRoute::Avatar(AvatarSubView::BoneOffsets),
    StudioRoute::Avatar(AvatarSubView::SpringBones),
    StudioRoute::Face(FaceSubView::CameraThresholds),
    StudioRoute::Face(FaceSubView::EyesBlink),
    StudioRoute::Face(FaceSubView::TransitionsSpring),
    StudioRoute::Ambiance(AmbianceSubView::Wind),
    StudioRoute::Ambiance(AmbianceSubView::CielabLighting),
    StudioRoute::Ambiance(AmbianceSubView::MToonShader),
    StudioRoute::PropsFx(PropsFxSubView::PropsAnchors),
    StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator),
    StudioRoute::SystemTelemetryTui,
];

pub fn ctrl_to_egui_rect(c: ControlBounds) -> Rect {
    Rect::from_min_size(Pos2::new(c.x, c.y), EguiVec2::new(c.width, c.height))
}

pub fn find_segmented_or_toolbar_points(root: &LayoutNode, ctrl: ControlBounds) -> Vec<Vec2> {
    find_sub_rects(root, ctrl.id, ctrl_to_egui_rect(ctrl))
}

fn find_sub_rects(node: &LayoutNode, target: WidgetId, rect: Rect) -> Vec<Vec2> {
    match node {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => children
            .iter()
            .find_map(|c| {
                let pts = find_sub_rects(c, target, rect);
                (!pts.is_empty()).then_some(pts)
            })
            .unwrap_or_default(),
        LayoutNode::TonalInspectorCard(card) => card
            .children
            .iter()
            .find_map(|c| {
                let pts = find_sub_rects(c, target, rect);
                (!pts.is_empty()).then_some(pts)
            })
            .unwrap_or_default(),
        LayoutNode::SegmentedGroup(g) if g.id == target => compute_segmented_rects(rect, g)
            .into_iter()
            .map(|r| {
                assert!(rect.expand(1.0).contains_rect(r));
                Vec2::new(r.center().x, r.center().y)
            })
            .collect(),
        LayoutNode::FloatingToolbar(tb) if tb.id == target && !tb.items.is_empty() => {
            (0..tb.items.len())
                .map(|i| {
                    let frac = (f32::from(u16::try_from(i).unwrap_or(0)) + 0.5)
                        / f32::from(u16::try_from(tb.items.len()).unwrap_or(1));
                    if tb.horizontal {
                        Vec2::new(rect.width().mul_add(frac, rect.min.x), rect.center().y)
                    } else {
                        Vec2::new(rect.center().x, rect.height().mul_add(frac, rect.min.y))
                    }
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Audits `audit_layout` + `audit_layout_strict` + per-control `egui` shape clipping on `actor`.
pub fn audit_actor_route_geometry_and_clipping(
    actor: &HeadlessActor,
    locale: UiLocale,
    width: u32,
    height: u32,
) -> Result<SolvedLayout, String> {
    let (_, dims) = load_studio_tokens()?;
    let root = build_actor_studio_tree(actor);
    let solved = solve_layout(&root, &dims, width, height).map_err(|e| e.to_string())?;
    let xray = audit_layout(&solved, &dims);
    if !xray.is_clean() {
        return Err(format!("route failed X-Ray audit: {xray:?}"));
    }
    let loc = FluentLocalizer::load(locale);
    let strict = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &solved,
            dims: &dims,
            config: StrictAuditConfig {
                window_width: f32::from(u16::try_from(width).unwrap_or(1600)),
                window_height: f32::from(u16::try_from(height).unwrap_or(1000)),
            },
        },
        &|k| loc.get(k).to_owned(),
    );
    if !strict.is_strict_clean() {
        return Err(format!("route failed strict layout audit: {strict:?}"));
    }
    verify_painted_shapes_clipped(&root, &solved, actor.store().shell().theme_mode, &loc)?;
    Ok(solved)
}

struct ShapeAuditCtx<'a> {
    egui_ctx: &'a Context,
    root_size: (f32, f32),
    root: &'a LayoutNode,
    styled: &'a StyledTree,
    localizer: &'a FluentLocalizer,
    win_rect: Rect,
}

fn verify_painted_shapes_clipped(
    root: &LayoutNode,
    solved: &SolvedLayout,
    theme_mode: ThemeMode,
    localizer: &FluentLocalizer,
) -> Result<(), String> {
    let (palettes, dims) = load_studio_tokens()?;
    let styled = StyledTree::from_layout(
        root,
        ResolvedTheme::resolve(theme_mode, &palettes, &dims),
        &dims,
    );
    let egui_ctx = Context::default();
    configure_recursive_fonts(
        &egui_ctx,
        None,
        dims.typography.ui_casual,
        dims.typography.telemetry_mono,
    );
    let audit_ctx = ShapeAuditCtx {
        egui_ctx: &egui_ctx,
        root_size: solved.root_size,
        root,
        styled: &styled,
        localizer,
        win_rect: Rect::from_min_size(Pos2::ZERO, EguiVec2::new(1600.0, 1000.0)),
    };
    for ctrl in &solved.controls {
        check_single_control_shapes(&audit_ctx, ctrl)?;
    }
    Ok(())
}

fn check_single_control_shapes(
    audit_ctx: &ShapeAuditCtx<'_>,
    ctrl: &ControlBounds,
) -> Result<(), String> {
    let rect = ctrl_to_egui_rect(*ctrl);
    if !audit_ctx.win_rect.expand(0.5).contains_rect(rect) {
        return Err(format!("control {:?} overflows window: {rect:?}", ctrl.id));
    }
    let single_solved = SolvedLayout {
        root_size: audit_ctx.root_size,
        surfaces: Vec::new(),
        controls: vec![*ctrl],
        anatomy: std::collections::BTreeMap::new(),
    };
    let raw = RawInput {
        screen_rect: Some(audit_ctx.win_rect),
        ..RawInput::default()
    };
    let mut out = audit_ctx.egui_ctx.run_ui(raw, |ui| {
        let frame = PaintFrame {
            root: audit_ctx.root,
            solved: &single_solved,
            styled: audit_ctx.styled,
            localizer: audit_ctx.localizer,
            viewport_textures: ViewportTextures::default(),
            switch_progress: None,
            camd_debug: None,
        };
        drop(paint_styled_region(ui, Pos2::ZERO, &frame));
    });
    out.textures_delta.clear();
    let allowed = rect.expand(4.5);
    for cs in &out.shapes {
        verify_clipped_shape(ctrl, rect, allowed, cs)?;
    }
    Ok(())
}

fn verify_clipped_shape(
    ctrl: &ControlBounds,
    rect: Rect,
    allowed: Rect,
    cs: &egui::epaint::ClippedShape,
) -> Result<(), String> {
    let raw_bb = cs.shape.visual_bounding_rect();
    let clipped_bb = raw_bb.intersect(cs.clip_rect);
    if raw_bb.is_positive()
        && clipped_bb.is_positive()
        && !allowed.expand(0.5).contains_rect(clipped_bb)
    {
        return Err(format!(
            "CLIPPING ESCAPE on {:?}: {clipped_bb:?} vs {rect:?}",
            ctrl.id
        ));
    }
    if cs.clip_rect.width() > rect.width() + 12.0 || cs.clip_rect.height() > rect.height() + 12.0 {
        return Err(format!(
            "UNCLIPPED SHAPE on {:?}: {:?} vs {rect:?}",
            ctrl.id, cs.clip_rect
        ));
    }
    Ok(())
}

#[test]
fn all_studio_routes_table_covers_14_distinct_views() {
    let set: std::collections::HashSet<_> = ALL_STUDIO_ROUTES.iter().collect();
    assert_eq!(set.len(), 14);
}
