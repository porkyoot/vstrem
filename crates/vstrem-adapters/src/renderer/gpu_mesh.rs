//! GPU mesh upload and shared uniform buffer helpers for [`VrmRenderer`].

use glam::Mat4;
use wgpu::util::DeviceExt;

use super::gpu_readback::OffscreenTargets;
use super::morph::MAX_MORPH_TARGETS;
use super::uniforms::{BonePaletteUniform, GpuVertex, MorphWeightsUniform, SceneUniforms};
use crate::vrm::VrmMesh;

/// Owned GPU uniform buffers shared across meshes in a frame.
pub struct OwnedUniformBuffers {
    /// Camera and lighting scene uniform buffer.
    pub scene: wgpu::Buffer,
    /// Skinning bone palette uniform buffer.
    pub bones: wgpu::Buffer,
    /// Morph target weights uniform buffer.
    pub morphs: wgpu::Buffer,
}

/// Uploaded GPU mesh buffers + morph target delta storage buffer.
pub struct GpuMesh {
    /// Skinned vertex buffer.
    pub vertex_buf: wgpu::Buffer,
    /// Triangle index buffer.
    pub index_buf: wgpu::Buffer,
    /// Number of indices to draw.
    pub index_count: u32,
    /// Number of vertices in the mesh.
    pub vertex_count: u32,
    /// Number of morph targets uploaded.
    pub target_count: u32,
    /// Material base color RGBA.
    pub base_color: [f32; 4],
    /// Material `MToon` shade color RGBA.
    pub shade_color: [f32; 4],
    /// Bind group referencing scene, bones, morph weights, and this mesh's morph deltas.
    pub bind_group: wgpu::BindGroup,
}

/// Creates initialized scene, bone-palette, and morph-weights GPU uniform buffers.
#[must_use]
pub fn create_uniform_buffers(device: &wgpu::Device) -> OwnedUniformBuffers {
    let init_scene = SceneUniforms {
        view_proj: Mat4::IDENTITY.to_cols_array_2d(),
        camera_pos: [0.0, 1.4, 1.6, 1.0],
        ambient_color: [1.0, 1.0, 1.0, 0.35],
        key_dir_intensity: [0.5, 0.7, 0.5, 0.85],
        key_color: [1.0; 4],
        rim_dir_intensity: [0.0, 0.6, -0.8, 0.6],
        rim_color: [1.0; 4],
        base_color: [1.0; 4],
        shade_color: [0.6, 0.6, 0.7, 1.0],
        morph_meta: [0; 4],
    };
    let scene = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vstrem_scene_ub"),
        contents: bytemuck::bytes_of(&init_scene),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let bones = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vstrem_bone_ub"),
        contents: bytemuck::bytes_of(&BonePaletteUniform::from_mats(&[])),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let morphs = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vstrem_morph_ub"),
        contents: bytemuck::bytes_of(&MorphWeightsUniform::from_weights(
            &[0.0; MAX_MORPH_TARGETS],
        )),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    OwnedUniformBuffers {
        scene,
        bones,
        morphs,
    }
}

/// Uploads a [`VrmMesh`] into GPU vertex, index, and morph-delta storage buffers.
#[must_use]
pub fn upload_gpu_mesh(
    device: &wgpu::Device,
    bgl: &wgpu::BindGroupLayout,
    shared: &OwnedUniformBuffers,
    mesh: &VrmMesh,
) -> GpuMesh {
    let gpu_verts: Vec<GpuVertex> = mesh.vertices.iter().map(GpuVertex::from).collect();
    let vertex_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vrm_vb"),
        contents: bytemuck::cast_slice(&gpu_verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let index_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vrm_ib"),
        contents: bytemuck::cast_slice(&mesh.indices),
        usage: wgpu::BufferUsages::INDEX,
    });
    let flat_deltas = flatten_morph_deltas(&mesh.morph_deltas);
    let morph_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vrm_morph_deltas"),
        contents: bytemuck::cast_slice(&flat_deltas),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let bind_group = create_mesh_bind_group(device, bgl, shared, &morph_buf);
    GpuMesh {
        vertex_buf,
        index_buf,
        index_count: u32::try_from(mesh.indices.len()).unwrap_or(0),
        vertex_count: u32::try_from(mesh.vertices.len()).unwrap_or(0),
        target_count: u32::try_from(mesh.morph_deltas.len()).unwrap_or(0),
        base_color: mesh.base_color,
        shade_color: mesh.shade_color,
        bind_group,
    }
}

fn flatten_morph_deltas(targets: &[Vec<[f32; 3]>]) -> Vec<[f32; 4]> {
    let mut flat = Vec::new();
    for target in targets {
        for d in target {
            flat.push([d[0], d[1], d[2], 0.0]);
        }
    }
    if flat.is_empty() {
        flat.push([0.0; 4]);
    }
    flat
}

fn create_mesh_bind_group(
    device: &wgpu::Device,
    bgl: &wgpu::BindGroupLayout,
    shared: &OwnedUniformBuffers,
    morph_buf: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("vrm_mesh_bg"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: shared.scene.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: shared.bones.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: shared.morphs.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: morph_buf.as_entire_binding(),
            },
        ],
    })
}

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

#[cfg(test)]
mod tests {
    use super::flatten_morph_deltas;

    #[test]
    fn flattens_morph_deltas_with_non_empty_placeholder() {
        assert_eq!(flatten_morph_deltas(&[]).len(), 1);
        let flat = flatten_morph_deltas(&[vec![[1.0, 2.0, 3.0]]]);
        assert_eq!(flat, vec![[1.0, 2.0, 3.0, 0.0]]);
    }
}
