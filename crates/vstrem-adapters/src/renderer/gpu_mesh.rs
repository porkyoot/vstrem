//! GPU mesh upload (per-mesh scene/bone uniforms + `baseColorTexture`) and pass encoding.

use glam::Mat4;
use wgpu::util::DeviceExt;

use super::gpu_types::{flatten_morph_deltas, upload_rgba_texture};
use super::morph::MAX_MORPH_TARGETS;
use super::uniforms::{BonePaletteUniform, GpuVertex, MorphWeightsUniform, SceneUniforms};
use crate::vrm::VrmMesh;

/// Shared GPU uniform buffers for particles and morph target weights.
pub struct OwnedUniformBuffers {
    /// Camera and lighting scene uniform buffer (used by particles).
    pub scene: wgpu::Buffer,
    /// Morph target weights uniform buffer shared across meshes.
    pub morphs: wgpu::Buffer,
}

/// Uploaded GPU mesh buffers, per-mesh scene & bone uniform buffers, and texture bind group.
pub struct GpuMesh {
    /// Optional glTF skin index driving this mesh.
    pub skin_index: Option<usize>,
    /// Per-mesh scene uniform buffer (carries mesh base/shade colors and `morph_meta`).
    pub scene_buf: wgpu::Buffer,
    /// Per-mesh bone skinning matrix palette buffer.
    pub bone_buf: wgpu::Buffer,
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
    /// Bind group referencing per-mesh scene, bones, morph weights, morph deltas, and base texture.
    pub bind_group: wgpu::BindGroup,
}

/// Upload context bundling `wgpu` device, queue, bind group layout, and sampler.
pub struct MeshUploadCtx<'a> {
    /// `wgpu` device.
    pub device: &'a wgpu::Device,
    /// `wgpu` queue (used to upload `RGBA8` textures).
    pub queue: &'a wgpu::Queue,
    /// VRM mesh bind group layout.
    pub bgl: &'a wgpu::BindGroupLayout,
    /// Linear filtering sampler for `baseColorTexture`.
    pub sampler: &'a wgpu::Sampler,
}

/// Creates initialized shared scene and morph-weights GPU uniform buffers.
#[must_use]
pub fn create_uniform_buffers(device: &wgpu::Device) -> OwnedUniformBuffers {
    let scene = create_scene_uniform_buffer(device);
    let morphs = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vstrem_morph_ub"),
        contents: bytemuck::bytes_of(&MorphWeightsUniform::from_weights(
            &[0.0; MAX_MORPH_TARGETS],
        )),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    OwnedUniformBuffers { scene, morphs }
}

fn create_scene_uniform_buffer(device: &wgpu::Device) -> wgpu::Buffer {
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
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vstrem_scene_ub"),
        contents: bytemuck::bytes_of(&init_scene),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    })
}

/// Uploads a [`VrmMesh`] into GPU vertex, index, morph-delta, uniform, and texture buffers.
#[must_use]
pub fn upload_gpu_mesh(
    ctx: &MeshUploadCtx<'_>,
    morphs_buf: &wgpu::Buffer,
    mesh: &VrmMesh,
) -> GpuMesh {
    let (vertex_buf, index_buf) = create_mesh_geom_buffers(ctx.device, mesh);
    let scene_buf = create_scene_uniform_buffer(ctx.device);
    let bone_buf = create_init_buf(
        ctx.device,
        "vrm_bone_ub",
        bytemuck::bytes_of(&BonePaletteUniform::from_mats(&[])),
        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    );
    let deltas_buf = create_init_buf(
        ctx.device,
        "vrm_morph_deltas",
        bytemuck::cast_slice(&flatten_morph_deltas(&mesh.morph_deltas)),
        wgpu::BufferUsages::STORAGE,
    );
    let tex_view = upload_rgba_texture(ctx.device, ctx.queue, mesh.base_texture.as_ref());
    let bind_group = build_mesh_bind_group(
        ctx,
        &MeshBindInputs {
            scene: &scene_buf,
            bones: &bone_buf,
            morphs: morphs_buf,
            deltas: &deltas_buf,
            tex_view: &tex_view,
        },
    );
    GpuMesh {
        skin_index: mesh.skin_index,
        scene_buf,
        bone_buf,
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

fn create_mesh_geom_buffers(device: &wgpu::Device, mesh: &VrmMesh) -> (wgpu::Buffer, wgpu::Buffer) {
    let gpu_verts: Vec<GpuVertex> = mesh.vertices.iter().map(GpuVertex::from).collect();
    let vb = create_init_buf(
        device,
        "vrm_vb",
        bytemuck::cast_slice(&gpu_verts),
        wgpu::BufferUsages::VERTEX,
    );
    let ib = create_init_buf(
        device,
        "vrm_ib",
        bytemuck::cast_slice(&mesh.indices),
        wgpu::BufferUsages::INDEX,
    );
    (vb, ib)
}

struct MeshBindInputs<'a> {
    scene: &'a wgpu::Buffer,
    bones: &'a wgpu::Buffer,
    morphs: &'a wgpu::Buffer,
    deltas: &'a wgpu::Buffer,
    tex_view: &'a wgpu::TextureView,
}

fn create_init_buf(
    device: &wgpu::Device,
    label: &str,
    contents: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents,
        usage,
    })
}

fn build_mesh_bind_group(ctx: &MeshUploadCtx<'_>, inputs: &MeshBindInputs<'_>) -> wgpu::BindGroup {
    ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("vrm_mesh_bg"),
        layout: ctx.bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: inputs.scene.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: inputs.bones.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: inputs.morphs.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: inputs.deltas.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(inputs.tex_view),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::Sampler(ctx.sampler),
            },
        ],
    })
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
