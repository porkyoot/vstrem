//! Diagnostic 3D overlays (`StagedTarget` only) for `screens 02, 03, 05, 06, 09, 10, 13`.

use std::f32::consts::TAU;

use glam::{Quat, Vec3};
use vstrem_domain::{HumanoidBone, ParticleEmitterShape};

use super::gizmo_anchors::{GizmoSceneCtx, resolve_bone_world};
use super::gizmo_primitives::GizmoMeshBuilder;

pub fn build_pedestal(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let bounds = ctx
        .state
        .avatar
        .as_ref()
        .and_then(|a| a.bounds)
        .or_else(|| ctx.asset.and_then(|a| a.metadata.bounds));
    let (c, outer_r) = bounds.map_or((Vec3::new(0.0, 0.02, 0.0), 0.72), |ab| {
        let ctr = ab.center();
        let r = (ab.horizontal_radius() * 1.45).clamp(0.32, 2.20);
        (Vec3::new(ctr.x, ab.foot_y() + 0.02, ctr.z), r)
    });
    let inner_r = outer_r * (0.48 / 0.72);
    let tick_in = outer_r * (0.62 / 0.72);
    let tick_out = outer_r * (0.78 / 0.72);
    b.set_color(ctx.pal.cyan);
    b.ring(c, Vec3::Y, outer_r);
    for i in 0..12_u8 {
        let ang = TAU * f32::from(i) / 12.0;
        let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
        b.beam(c + dir * tick_in, c + dir * tick_out, 0.008);
    }
    b.set_color(ctx.pal.z);
    b.ring(c, Vec3::Y, inner_r);
}

pub fn build_xray_armature(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let pairs = [
        (HumanoidBone::Hips, HumanoidBone::Spine),
        (HumanoidBone::Spine, HumanoidBone::Chest),
        (HumanoidBone::Chest, HumanoidBone::Neck),
        (HumanoidBone::Neck, HumanoidBone::Head),
        (HumanoidBone::Chest, HumanoidBone::LeftUpperArm),
        (HumanoidBone::LeftUpperArm, HumanoidBone::LeftLowerArm),
        (HumanoidBone::LeftLowerArm, HumanoidBone::LeftHand),
        (HumanoidBone::Chest, HumanoidBone::RightUpperArm),
        (HumanoidBone::RightUpperArm, HumanoidBone::RightLowerArm),
        (HumanoidBone::RightLowerArm, HumanoidBone::RightHand),
    ];
    for (a, bn) in pairs {
        let pa = resolve_bone_world(a, ctx.asset, ctx.world);
        let pb = resolve_bone_world(bn, ctx.asset, ctx.world);
        b.set_color(ctx.pal.cyan);
        b.beam(pa, pb, 0.012);
        b.set_color(ctx.pal.magenta);
        b.octahedron(pa, Quat::IDENTITY, 0.028);
    }
}

pub fn build_spring_overlay(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    b.set_color(ctx.pal.magenta);
    b.ring(
        resolve_bone_world(HumanoidBone::Head, ctx.asset, ctx.world),
        Vec3::Y,
        0.16,
    );
    b.ring(
        resolve_bone_world(HumanoidBone::Chest, ctx.asset, ctx.world),
        Vec3::Y,
        0.20,
    );
    b.set_color(ctx.pal.cyan);
    if let Some(a) = ctx.asset {
        for chain in &a.spring_chains {
            for pair in chain.joint_nodes.windows(2) {
                if let (Some(m0), Some(m1)) = (ctx.world.get(pair[0]), ctx.world.get(pair[1])) {
                    b.beam(m0.w_axis.truncate(), m1.w_axis.truncate(), 0.015);
                }
            }
        }
    }
}

pub fn build_face_wireframe(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let head = resolve_bone_world(HumanoidBone::Head, ctx.asset, ctx.world);
    b.set_color(ctx.pal.cyan);
    b.wire_box(
        head + Vec3::new(0.0, 0.04, 0.06),
        Vec3::new(0.11, 0.12, 0.08),
    );
    b.set_color(ctx.pal.magenta);
    b.arrow(head + Vec3::new(-0.04, 0.05, 0.10), Vec3::Z, 0.22);
    b.arrow(head + Vec3::new(0.04, 0.05, 0.10), Vec3::Z, 0.22);
}

pub fn build_wind_streamlines(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let w = &ctx.state.wind;
    let dir = Vec3::new(w.direction_rad.sin(), 0.0, w.direction_rad.cos());
    let len = w.speed.get().mul_add(0.45, 0.25);
    b.set_color(ctx.pal.z);
    for (i, y) in [0.65_f32, 0.90, 1.15, 1.40].into_iter().enumerate() {
        let x = (f32::from(u8::try_from(i).unwrap_or(0)) - 1.5) * 0.28;
        b.arrow(Vec3::new(x, y, -0.35), dir, len);
    }
}

pub fn build_light_ray(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let key_light = &ctx.state.lighting.key_light;
    let dir = key_light.direction.normalize_or_zero();
    let origin = Vec3::new(0.0, 1.35, 0.0) + dir * 1.1;
    b.set_color(ctx.pal.y);
    b.arrow(origin, -dir, 0.55);
    b.set_color(ctx.pal.magenta);
    b.octahedron(origin, Quat::IDENTITY, 0.05);
}

pub fn build_emitter_volume(b: &mut GizmoMeshBuilder, ctx: &GizmoSceneCtx<'_>) {
    let center = Vec3::new(0.0, 1.55, 0.0);
    let emission = ctx.state.particle_preset.emission;
    match emission.shape {
        ParticleEmitterShape::Cone => {
            b.set_color(ctx.pal.cyan);
            b.ring(center - Vec3::Y * 0.25, Vec3::Y, 0.10);
            for i in 0..4_u8 {
                let a = TAU * f32::from(i) / 4.0;
                let p0 = center + Vec3::new(a.cos() * 0.10, -0.25, a.sin() * 0.10);
                let p1 = center + Vec3::new(a.cos() * 0.34, 0.25, a.sin() * 0.34);
                b.beam(p0, p1, 0.008);
            }
            b.set_color(ctx.pal.magenta);
            b.ring(center + Vec3::Y * 0.25, Vec3::Y, 0.34);
        }
        ParticleEmitterShape::Sphere => {
            b.set_color(ctx.pal.cyan);
            b.ring(center, Vec3::X, 0.30);
            b.ring(center, Vec3::Z, 0.30);
            b.set_color(ctx.pal.magenta);
            b.ring(center, Vec3::Y, 0.30);
        }
        ParticleEmitterShape::Box => {
            b.set_color(ctx.pal.cyan);
            b.wire_box(center, Vec3::splat(0.28));
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppState, ParticleEmitterShape};

    use super::super::gizmo_primitives::GizmoPalette;
    use super::{
        GizmoMeshBuilder, GizmoSceneCtx, build_emitter_volume, build_light_ray, build_pedestal,
        build_wind_streamlines,
    };

    #[test]
    fn diagnostic_overlays_emit_non_empty_geometry() {
        let mut state = AppState::default();
        let pal = GizmoPalette::from_embedded_tokens();
        let ctx = GizmoSceneCtx {
            state: &state,
            asset: None,
            world: &[],
            pal: &pal,
        };
        let mut b = GizmoMeshBuilder::new(pal.cyan);
        build_pedestal(&mut b, &ctx);
        build_wind_streamlines(&mut b, &ctx);
        build_light_ray(&mut b, &ctx);
        for shape in [
            ParticleEmitterShape::Cone,
            ParticleEmitterShape::Sphere,
            ParticleEmitterShape::Box,
        ] {
            state.particle_preset.emission.shape = shape;
            let sctx = GizmoSceneCtx {
                state: &state,
                asset: None,
                world: &[],
                pal: &pal,
            };
            build_emitter_volume(&mut b, &sctx);
        }
        assert!(!b.finish().is_empty());
    }
}
