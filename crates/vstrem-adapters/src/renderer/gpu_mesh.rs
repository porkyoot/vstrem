//! GPU mesh upload (per-mesh scene/bone uniforms + `baseColorTexture`) and pass encoding.

use super::gpu_pipelines::MeshPipelineKind;
use super::gpu_types::{create_init_buf, flatten_morph_deltas, upload_rgba_texture};
use super::morph::MAX_MORPH_TARGETS;
use super::uniforms::{BonePaletteUniform, GpuVertex, MorphWeightsUniform, SceneUniforms};
use crate::vrm::{MToonMaterialParams, MaterialAlphaMode, UvTransform, VrmMesh};

/// Shared GPU uniform buffers for particles.
pub struct OwnedUniformBuffers {
    /// Camera and lighting scene uniform buffer (used by particles).
    pub scene: wgpu::Buffer,
}

/// Uploaded GPU mesh buffers, per-mesh scene, bone & morph uniform buffers, and texture bind group.
pub struct GpuMesh {
    /// Source glTF mesh index.
    pub mesh_index: usize,
    /// Optional glTF node index referencing this mesh.
    pub node_index: Option<usize>,
    /// Optional glTF skin index driving this mesh.
    pub skin_index: Option<usize>,
    /// Optional glTF material index for `textureTransformBinds` and `materialColorBinds`.
    pub material_index: Option<usize>,
    /// Per-mesh scene uniform buffer (carries mesh colors, UV transform, and `morph_meta`).
    pub scene_buf: wgpu::Buffer,
    /// Per-mesh bone skinning matrix palette buffer.
    pub bone_buf: wgpu::Buffer,
    /// Per-mesh morph target weights uniform buffer.
    pub morph_buf: wgpu::Buffer,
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
    /// Full `MToon` 1.0 / 0.x shading parameters.
    pub mtoon: MToonMaterialParams,
    /// Base `KHR_texture_transform` UV transform.
    pub base_uv_transform: UvTransform,
    /// glTF 2.0 / VRM 1.0 alpha blending mode.
    pub alpha_mode: MaterialAlphaMode,
    /// Rasterization & depth-write pipeline variant (`doubleSided` + `alphaMode`).
    pub pipeline_kind: MeshPipelineKind,
    /// Bind group referencing per-mesh scene, bones, morphs, deltas, and `MToon` textures.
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

/// Creates initialized shared scene GPU uniform buffer.
#[must_use]
pub fn create_uniform_buffers(device: &wgpu::Device) -> OwnedUniformBuffers {
    let scene = create_scene_uniform_buffer(device);
    OwnedUniformBuffers { scene }
}

fn create_scene_uniform_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    let init_scene: SceneUniforms = bytemuck::Zeroable::zeroed();
    create_init_buf(
        device,
        "vstrem_scene_ub",
        bytemuck::bytes_of(&init_scene),
        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    )
}

struct MeshUniformBufs {
    scene: wgpu::Buffer,
    bones: wgpu::Buffer,
    morphs: wgpu::Buffer,
    deltas: wgpu::Buffer,
}

fn create_mesh_uniform_bufs(device: &wgpu::Device, mesh: &VrmMesh) -> MeshUniformBufs {
    let scene = create_scene_uniform_buffer(device);
    let bones = create_init_buf(
        device,
        "vrm_bone_ub",
        bytemuck::bytes_of(&BonePaletteUniform::from_mats(&[])),
        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    );
    let morphs = create_init_buf(
        device,
        "vrm_morph_ub",
        bytemuck::bytes_of(&MorphWeightsUniform::from_weights(
            &[0.0; MAX_MORPH_TARGETS],
        )),
        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    );
    let deltas = create_init_buf(
        device,
        "vrm_morph_deltas",
        bytemuck::cast_slice(&flatten_morph_deltas(&mesh.morph_deltas)),
        wgpu::BufferUsages::STORAGE,
    );
    MeshUniformBufs {
        scene,
        bones,
        morphs,
        deltas,
    }
}

struct MeshTexViews {
    base: wgpu::TextureView,
    shade: wgpu::TextureView,
    emissive: wgpu::TextureView,
    matcap: wgpu::TextureView,
}

fn upload_mesh_tex_views(ctx: &MeshUploadCtx<'_>, mesh: &VrmMesh) -> MeshTexViews {
    let white = [255_u8, 255, 255, 255];
    let black = [0_u8, 0, 0, 255];
    MeshTexViews {
        base: upload_rgba_texture(ctx.device, ctx.queue, mesh.base_texture.as_ref(), white),
        shade: upload_rgba_texture(ctx.device, ctx.queue, mesh.shade_texture.as_ref(), white),
        emissive: upload_rgba_texture(ctx.device, ctx.queue, mesh.emissive_texture.as_ref(), white),
        matcap: upload_rgba_texture(ctx.device, ctx.queue, mesh.matcap_texture.as_ref(), black),
    }
}

/// Uploads a [`VrmMesh`] into GPU vertex, index, morph-delta, uniform, and `MToon` texture buffers.
#[must_use]
pub fn upload_gpu_mesh(ctx: &MeshUploadCtx<'_>, mesh: &VrmMesh) -> GpuMesh {
    let (vertex_buf, index_buf) = create_mesh_geom_buffers(ctx.device, mesh);
    let bufs = create_mesh_uniform_bufs(ctx.device, mesh);
    let views = upload_mesh_tex_views(ctx, mesh);
    let bind_group = build_mesh_bind_group(ctx, &bufs, &views);
    GpuMesh {
        mesh_index: mesh.mesh_index,
        node_index: mesh.node_index,
        skin_index: mesh.skin_index,
        material_index: mesh.material_index,
        scene_buf: bufs.scene,
        bone_buf: bufs.bones,
        morph_buf: bufs.morphs,
        vertex_buf,
        index_buf,
        index_count: u32::try_from(mesh.indices.len()).unwrap_or(0),
        vertex_count: u32::try_from(mesh.vertices.len()).unwrap_or(0),
        target_count: u32::try_from(mesh.morph_deltas.len()).unwrap_or(0),
        base_color: mesh.base_color,
        shade_color: mesh.shade_color,
        mtoon: mesh.mtoon,
        base_uv_transform: mesh.base_uv_transform,
        alpha_mode: mesh.alpha_mode,
        pipeline_kind: MeshPipelineKind::from_material(mesh.alpha_mode, &mesh.mtoon),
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

fn build_mesh_bind_group(
    ctx: &MeshUploadCtx<'_>,
    bufs: &MeshUniformBufs,
    views: &MeshTexViews,
) -> wgpu::BindGroup {
    let entries = [
        buf_entry(0, &bufs.scene),
        buf_entry(1, &bufs.bones),
        buf_entry(2, &bufs.morphs),
        buf_entry(3, &bufs.deltas),
        tex_entry(4, &views.base),
        wgpu::BindGroupEntry {
            binding: 5,
            resource: wgpu::BindingResource::Sampler(ctx.sampler),
        },
        tex_entry(6, &views.shade),
        tex_entry(7, &views.emissive),
        tex_entry(8, &views.matcap),
    ];
    ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("vrm_mesh_bg"),
        layout: ctx.bgl,
        entries: &entries,
    })
}

fn buf_entry(binding: u32, buf: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: buf.as_entire_binding(),
    }
}

const fn tex_entry(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(view),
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
