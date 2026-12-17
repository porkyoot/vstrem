//! Offscreen `wgpu` VRM + particle render pass encoder.

use super::gpu_mesh::GpuMesh;
use super::gpu_pipelines::{MeshPipelineKind, VrmPipelineSet};
use super::gpu_readback::OffscreenTargets;
use super::material_expr::{ResolvedMaterialState, resolve_material_overrides};
use super::morph::{MorphTargetFilter, resolve_facial_mesh_morph_weights};
use super::pose::compute_skin_palette;
use super::uniforms::{
    BonePaletteUniform, CameraUniformInput, MaterialUniformInput, MorphWeightsUniform,
    build_scene_uniforms,
};
use crate::vrm::{LoadedVrmAsset, MToonMaterialParams, MaterialAlphaMode, UvTransform};
use vstrem_domain::{AppState, MToonShaderParams, ShaderPipelineMode};

/// VRM mesh draw inputs for [`encode_offscreen_pass`].
pub struct VrmPassInput<'a> {
    /// All 4 VRM `MToon` `(depth_write, cull_mode)` pipeline variants.
    pub pipelines: &'a VrmPipelineSet,
    /// Uploaded GPU meshes to draw in render-queue order.
    pub meshes: &'a [GpuMesh],
}

/// Particle draw inputs for [`encode_offscreen_pass`].
pub struct ParticlePassInput<'a> {
    /// Particle render pipeline.
    pub pipeline: &'a wgpu::RenderPipeline,
    /// Particle scene uniform bind group.
    pub bind_group: &'a wgpu::BindGroup,
    /// Optional instanced particle vertex buffer.
    pub buffer: Option<&'a wgpu::Buffer>,
    /// Number of particle instances to draw.
    pub count: u32,
}

/// Encodes the VRM `MToon` mesh pass and autonomous `StageFx` particle pass onto `targets`.
pub fn encode_offscreen_pass(
    encoder: &mut wgpu::CommandEncoder,
    targets: &OffscreenTargets,
    vrm: &VrmPassInput<'_>,
    particles: &ParticlePassInput<'_>,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("vstrem_vrm_pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &targets.color_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &targets.depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    draw_vrm_meshes(&mut pass, vrm);
    if let Some(pbuf) = particles.buffer
        && particles.count > 0
    {
        pass.set_pipeline(particles.pipeline);
        pass.set_bind_group(0, particles.bind_group, &[]);
        pass.set_vertex_buffer(0, pbuf.slice(..));
        pass.draw(0..6, 0..particles.count);
    }
}

fn draw_vrm_meshes<'a>(pass: &mut wgpu::RenderPass<'a>, vrm: &VrmPassInput<'a>) {
    let mut last_kind: Option<MeshPipelineKind> = None;
    for mesh in vrm.meshes {
        if last_kind != Some(mesh.pipeline_kind) {
            pass.set_pipeline(vrm.pipelines.for_kind(mesh.pipeline_kind));
            last_kind = Some(mesh.pipeline_kind);
        }
        pass.set_bind_group(0, &mesh.bind_group, &[]);
        pass.set_vertex_buffer(0, mesh.vertex_buf.slice(..));
        pass.set_index_buffer(mesh.index_buf.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.index_count, 0, 0..1);
    }
}

/// Frame context for [`upload_mesh_palettes`].
pub struct MeshPaletteFrame<'a> {
    /// Loaded VRM asset owning all skin definitions.
    pub asset: &'a LoadedVrmAsset,
    /// Posed world-space node transforms.
    pub world_transforms: &'a [glam::Mat4],
    /// Camera view-projection and eye position.
    pub camera: CameraUniformInput,
    /// Current application state (CIELAB lighting).
    pub state: &'a AppState,
}

/// Builds the scene uniform block for the `StageFxSystem` particle billboard pass.
#[must_use]
pub fn build_particle_scene(
    camera: CameraUniformInput,
    state: &AppState,
) -> super::uniforms::SceneUniforms {
    build_scene_uniforms(
        camera,
        &state.lighting,
        MaterialUniformInput {
            base_color: [1.0; 4],
            shade_color: [0.6, 0.6, 0.7, 1.0],
            mtoon: MToonMaterialParams::default(),
            uv_transform: UvTransform::default(),
            alpha_mode: MaterialAlphaMode::Blend,
        },
    )
}

/// Uploads per-mesh scene uniforms (colors, UV transforms, `morph_meta`), morph weights,
/// and skinning palettes.
pub fn upload_mesh_palettes(queue: &wgpu::Queue, meshes: &[GpuMesh], frame: &MeshPaletteFrame<'_>) {
    for mesh in meshes {
        upload_single_mesh(queue, mesh, frame);
    }
}

fn upload_single_mesh(queue: &wgpu::Queue, mesh: &GpuMesh, frame: &MeshPaletteFrame<'_>) {
    let resolved_mat = resolve_material_overrides(
        &frame.state.expression,
        &frame.asset.expression_bindings,
        mesh.material_index,
        ResolvedMaterialState {
            base_color: mesh.base_color,
            shade_color: mesh.shade_color,
            uv_transform: mesh.base_uv_transform,
        },
    );
    let mat = MaterialUniformInput {
        base_color: resolved_mat.base_color,
        shade_color: resolved_mat.shade_color,
        mtoon: apply_studio_mtoon_overrides(mesh.mtoon, &frame.state.mtoon),
        uv_transform: resolved_mat.uv_transform,
        alpha_mode: mesh.alpha_mode,
    };
    let mut scene_u = build_scene_uniforms(frame.camera, &frame.state.lighting, mat);
    scene_u.morph_meta = [mesh.vertex_count, mesh.target_count, 0, 0];
    queue.write_buffer(&mesh.scene_buf, 0, bytemuck::bytes_of(&scene_u));

    let morph_w = resolve_facial_mesh_morph_weights(
        &frame.state.facial,
        &frame.state.expression,
        &frame.asset.expression_bindings,
        MorphTargetFilter {
            version: frame.asset.metadata.version,
            node_index: mesh.node_index,
            mesh_index: mesh.mesh_index,
        },
    );
    queue.write_buffer(
        &mesh.morph_buf,
        0,
        bytemuck::bytes_of(&MorphWeightsUniform::from_weights(&morph_w)),
    );

    let mut palette = compute_skin_palette(frame.asset, mesh.skin_index, frame.world_transforms);
    if mesh.skin_index.is_none()
        && let Some(node_idx) = mesh.node_index
        && let Some(&world) = frame.world_transforms.get(node_idx)
        && world.is_finite()
    {
        palette[0] = world;
    }
    queue.write_buffer(
        &mesh.bone_buf,
        0,
        bytemuck::bytes_of(&BonePaletteUniform::from_mats(&palette)),
    );
}

struct ToonShadingFactors {
    toony: f32,
    shift: f32,
    gi_eq: f32,
}

fn apply_studio_mtoon_overrides(
    base: crate::vrm::MToonMaterialParams,
    studio: &MToonShaderParams,
) -> crate::vrm::MToonMaterialParams {
    let mult = if studio.emissive_multiplier.is_finite() {
        studio.emissive_multiplier.max(0.0)
    } else {
        1.0
    };
    let factors = match studio.pipeline {
        ShaderPipelineMode::Unlit => ToonShadingFactors {
            toony: 0.0,
            shift: 1.0,
            gi_eq: 1.0,
        },
        ShaderPipelineMode::MToon1 | ShaderPipelineMode::LilToonStyle => ToonShadingFactors {
            toony: studio.shade_toony.get(),
            shift: studio.shade_shift.get(),
            gi_eq: base.gi_equalization,
        },
    };
    crate::vrm::MToonMaterialParams {
        shading_toony: factors.toony,
        shading_shift: factors.shift,
        gi_equalization: factors.gi_eq,
        rim_fresnel_power: (studio.rim_fresnel_power.get() * 10.0).max(0.01),
        rim_lift: studio.rim_lift.get(),
        rim_lighting_mix: (base.rim_lighting_mix * studio.rim_intensity.get() * 2.0)
            .clamp(0.0, 1.0),
        emissive_factor: [
            base.emissive_factor[0] * mult,
            base.emissive_factor[1] * mult,
            base.emissive_factor[2] * mult,
        ],
        ..base
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn offscreen_pass_module_compiles() {
        assert_eq!(std::mem::size_of::<u32>(), 4);
    }
}
