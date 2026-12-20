//! Interactive 3D gizmos (`screen-04`, `07`, `12`) and attached prop geometry builder.

use glam::{Quat, Vec3};
use vstrem_domain::{
    AmbianceSubView, AvatarSubView, FaceSubView, HumanoidBone, PropsFxSubView, StudioRoute,
};

pub use super::gizmo_anchors::{
    GizmoSceneCtx, active_prop_world_center, resolve_bone_world, resolve_prop_anchor_world,
};
use super::gizmo_overlays::{
    build_emitter_volume, build_face_wireframe, build_light_ray, build_pedestal,
    build_spring_overlay, build_wind_streamlines, build_xray_armature,
};
use super::gizmo_primitives::{GizmoMeshBuilder, GizmoVertex};

/// Canonical radius for `screen-04` spherical rotation rings in meters (`1.60m` reference avatar).
pub const BONE_GIZMO_RADIUS_M: f32 = 0.24;
/// Canonical arrow length for `screen-12` combined Move + Scale gizmo in meters (`1.60m` reference avatar).
pub const PROP_GIZMO_AXIS_LEN_M: f32 = 0.32;

/// Returns the proportional gizmo scale factor for `state.avatar` (`1.0` when `None` or `1.60m`).
#[must_use]
pub fn avatar_gizmo_scale(state: &vstrem_domain::AppState) -> f32 {
    state
        .avatar
        .as_ref()
        .and_then(|a| a.bounds)
        .map_or(1.0, vstrem_domain::AvatarBounds::scale_factor)
}

/// Builds 3D geometry for all visible attached props (rendered in both `LiveTarget` and `StagedTarget`).
#[must_use]
pub fn build_prop_vertices(ctx: &GizmoSceneCtx<'_>) -> Vec<GizmoVertex> {
    let mut b = GizmoMeshBuilder::new(ctx.pal.magenta);
    let props = &ctx.state.props.props;
    for prop in props.values().filter(|p| p.visible) {
        let anchor = resolve_prop_anchor_world(prop.slot, ctx.asset, ctx.world);
        let pos = anchor + prop.local_offset;
        let radius = prop.scale.clamp(0.1, 4.0) * 0.085;
        b.set_color(ctx.pal.magenta);
        b.octahedron(pos, prop.local_rotation, radius);
        b.set_color(ctx.pal.cyan);
        b.ring(pos, prop.local_rotation * Vec3::Y, radius * 1.15);
    }
    b.finish()
}

/// Builds `StagedTarget`-exclusive 3D gizmos & diagnostic overlays for `route`.
#[must_use]
pub fn build_gizmo_vertices(route: StudioRoute, ctx: &GizmoSceneCtx<'_>) -> Vec<GizmoVertex> {
    let mut b = GizmoMeshBuilder::new(ctx.pal.cyan);
    match route {
        StudioRoute::Avatar(sub) => build_avatar_gizmo(&mut b, sub, ctx),
        StudioRoute::Face(sub) => build_face_gizmo(&mut b, sub, ctx),
        StudioRoute::Ambiance(sub) => build_ambiance_gizmo(&mut b, sub, ctx),
        StudioRoute::PropsFx(sub) => build_props_fx_gizmo(&mut b, sub, ctx),
        StudioRoute::LiveStudio | StudioRoute::SystemTelemetryTui => {}
    }
    b.finish()
}

fn build_avatar_gizmo(b: &mut GizmoMeshBuilder, sub: AvatarSubView, ctx: &GizmoSceneCtx<'_>) {
    match sub {
        AvatarSubView::Library => build_pedestal(b, ctx),
        AvatarSubView::OscKalman => build_xray_armature(b, ctx),
        AvatarSubView::BoneOffsets => build_bone_gizmo(b, ctx),
        AvatarSubView::SpringBones => build_spring_overlay(b, ctx),
    }
}

fn build_face_gizmo(b: &mut GizmoMeshBuilder, sub: FaceSubView, ctx: &GizmoSceneCtx<'_>) {
    match sub {
        FaceSubView::CameraThresholds => build_face_wireframe(b, ctx),
        FaceSubView::EyesBlink => build_gaze_reticle(b, ctx),
        FaceSubView::TransitionsSpring => {}
    }
}

fn build_ambiance_gizmo(b: &mut GizmoMeshBuilder, sub: AmbianceSubView, ctx: &GizmoSceneCtx<'_>) {
    match sub {
        AmbianceSubView::Wind => build_wind_streamlines(b, ctx),
        AmbianceSubView::CielabLighting => build_light_ray(b, ctx),
        AmbianceSubView::MToonShader => {}
    }
}

fn build_props_fx_gizmo(b: &mut GizmoMeshBuilder, sub: PropsFxSubView, ctx: &GizmoSceneCtx<'_>) {
    match sub {
        PropsFxSubView::PropsAnchors => build_prop_gizmo(b, ctx),
        PropsFxSubView::ParticleFxCreator => build_emitter_volume(b, ctx),
    }
}

fn build_bone_gizmo(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let scale = avatar_gizmo_scale(ctx.state);
    let ring_r = BONE_GIZMO_RADIUS_M * scale;
    let bone = ctx.state.tracking_tuning.selected_bone;
    let center = resolve_bone_world(bone, ctx.asset, ctx.world);
    for (axis, col) in [
        (Vec3::X, ctx.pal.x),
        (Vec3::Y, ctx.pal.y),
        (Vec3::Z, ctx.pal.z),
    ] {
        b.set_color(col);
        b.ring(center, axis, ring_r);
    }
    b.set_color(ctx.pal.cyan);
    b.octahedron(center, Quat::IDENTITY, 0.032 * scale);
    if ctx.state.tracking_tuning.bone_mirror_symmetry
        && let Some(mirror) = vstrem_core::studio::sagittal_twin(bone)
    {
        let mpos = resolve_bone_world(mirror, ctx.asset, ctx.world);
        b.set_color(ctx.pal.magenta);
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            b.ring(mpos, axis, ring_r);
        }
        b.octahedron(mpos, Quat::IDENTITY, 0.032 * scale);
    }
}

fn build_gaze_reticle(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let head = resolve_bone_world(HumanoidBone::Head, ctx.asset, ctx.world);
    let target = ctx.state.tracking_tuning.gaze_target;
    b.set_color(ctx.pal.cyan);
    b.beam(head + Vec3::new(-0.04, 0.04, 0.08), target, 0.006);
    b.beam(head + Vec3::new(0.04, 0.04, 0.08), target, 0.006);
    b.set_color(ctx.pal.magenta);
    b.ring(target, Vec3::Z, 0.075);
    b.octahedron(target, Quat::IDENTITY, 0.036);
}

fn build_prop_gizmo(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let scale = avatar_gizmo_scale(ctx.state);
    let axis_len = PROP_GIZMO_AXIS_LEN_M * scale;
    let center = active_prop_world_center(ctx.state, ctx.asset, ctx.world);
    for (axis, col) in [
        (Vec3::X, ctx.pal.x),
        (Vec3::Y, ctx.pal.y),
        (Vec3::Z, ctx.pal.z),
    ] {
        b.set_color(col);
        b.arrow(center, axis, axis_len);
    }
    b.set_color(ctx.pal.magenta);
    b.octahedron(center, Quat::IDENTITY, 0.048 * scale);
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppState, AvatarSubView, FaceSubView, PropsFxSubView, StudioRoute};

    use super::super::gizmo_primitives::GizmoPalette;
    use super::{GizmoSceneCtx, build_gizmo_vertices};

    #[test]
    fn builds_non_empty_gizmos_for_staged_routes_and_empty_for_live() {
        let state = AppState::default();
        let pal = GizmoPalette::from_embedded_tokens();
        let ctx = GizmoSceneCtx {
            state: &state,
            asset: None,
            world: &[],
            pal: &pal,
        };
        assert!(build_gizmo_vertices(StudioRoute::LiveStudio, &ctx).is_empty());
        assert!(
            !build_gizmo_vertices(StudioRoute::Avatar(AvatarSubView::BoneOffsets), &ctx).is_empty()
        );
        assert!(!build_gizmo_vertices(StudioRoute::Face(FaceSubView::EyesBlink), &ctx).is_empty());
        assert!(
            !build_gizmo_vertices(StudioRoute::PropsFx(PropsFxSubView::PropsAnchors), &ctx)
                .is_empty()
        );
        assert!(
            !build_gizmo_vertices(
                StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator),
                &ctx
            )
            .is_empty()
        );
    }
}
