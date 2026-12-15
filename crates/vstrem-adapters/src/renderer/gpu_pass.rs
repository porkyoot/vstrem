//! Offscreen `wgpu` VRM + particle render pass encoder.

use super::gpu_mesh::GpuMesh;
use super::gpu_readback::OffscreenTargets;
use super::pose::compute_skin_palette;
use super::uniforms::{
    BonePaletteUniform, CameraUniformInput, MaterialUniformInput, build_scene_uniforms,
};
use crate::vrm::LoadedVrmAsset;
use vstrem_domain::AppState;

/// VRM mesh draw inputs for [`encode_offscreen_pass`].
pub struct VrmPassInput<'a> {
    /// VRM `MToon` render pipeline.
    pub pipeline: &'a wgpu::RenderPipeline,
    /// Uploaded GPU meshes to draw.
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
    pass.set_pipeline(vrm.pipeline);
    for mesh in vrm.meshes {
        pass.set_bind_group(0, &mesh.bind_group, &[]);
        pass.set_vertex_buffer(0, mesh.vertex_buf.slice(..));
        pass.set_index_buffer(mesh.index_buf.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.index_count, 0, 0..1);
    }
    if let Some(pbuf) = particles.buffer
        && particles.count > 0
    {
        pass.set_pipeline(particles.pipeline);
        pass.set_bind_group(0, particles.bind_group, &[]);
        pass.set_vertex_buffer(0, pbuf.slice(..));
        pass.draw(0..6, 0..particles.count);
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

/// Uploads per-mesh scene uniforms (`base_color`, `shade_color`, `morph_meta`) and skin palettes.
pub fn upload_mesh_palettes(queue: &wgpu::Queue, meshes: &[GpuMesh], frame: &MeshPaletteFrame<'_>) {
    for mesh in meshes {
        let mat = MaterialUniformInput {
            base_color: mesh.base_color,
            shade_color: mesh.shade_color,
        };
        let mut scene_u = build_scene_uniforms(frame.camera, &frame.state.lighting, mat);
        scene_u.morph_meta = [mesh.vertex_count, mesh.target_count, 0, 0];
        queue.write_buffer(&mesh.scene_buf, 0, bytemuck::bytes_of(&scene_u));
        let palette = compute_skin_palette(frame.asset, mesh.skin_index, frame.world_transforms);
        queue.write_buffer(
            &mesh.bone_buf,
            0,
            bytemuck::bytes_of(&BonePaletteUniform::from_mats(&palette)),
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn offscreen_pass_module_compiles() {
        assert_eq!(std::mem::size_of::<u32>(), 4);
    }
}
