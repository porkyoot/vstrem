//! `wgpu` overlay pipeline set (`particle`, `prop_3d`, and `StagedTarget` `gizmo_xray`)
//! with pre-allocated reusable `VERTEX | COPY_DST` buffers.

use super::gizmo_primitives::{GizmoPalette, GizmoVertex};
use super::gpu_pipelines::{SimplePipelineSpec, create_particle_pipeline, create_simple_pipeline};
use super::gpu_types::create_particle_bind_group;
use super::pipeline_set::depth_stencil_state;
use super::shaders::GIZMO_WGSL;
use super::uniforms::ParticleInstance;

const INITIAL_PARTICLE_CAP: usize = 256;
const INITIAL_PROP_VERT_CAP: usize = 4_096;
const INITIAL_GIZMO_VERT_CAP: usize = 16_384;

/// Pre-allocated `VERTEX | COPY_DST` GPU buffer reused across frames via `queue.write_buffer`.
struct ReusableVertexBuffer {
    label: &'static str,
    buf: wgpu::Buffer,
    byte_cap: usize,
}

impl ReusableVertexBuffer {
    fn with_item_capacity<T>(device: &wgpu::Device, label: &'static str, item_cap: usize) -> Self {
        let byte_cap = item_cap.saturating_mul(std::mem::size_of::<T>()).max(64);
        let buf = alloc_vertex_buf(device, label, byte_cap);
        Self {
            label,
            buf,
            byte_cap,
        }
    }

    /// Writes `items` into the pre-allocated buffer (growing capacity by 2x only if exceeded)
    /// and returns a reference to the backing `wgpu::Buffer` when non-empty.
    pub fn upload<'a, T: bytemuck::Pod>(
        &'a mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        items: &[T],
    ) -> Option<&'a wgpu::Buffer> {
        if items.is_empty() {
            return None;
        }
        let bytes = bytemuck::cast_slice(items);
        if bytes.len() > self.byte_cap {
            self.byte_cap = bytes.len().next_power_of_two().max(64);
            self.buf = alloc_vertex_buf(device, self.label, self.byte_cap);
        }
        queue.write_buffer(&self.buf, 0, bytes);
        Some(&self.buf)
    }
}

fn alloc_vertex_buf(device: &wgpu::Device, label: &str, byte_cap: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: u64::try_from(byte_cap).unwrap_or(64),
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Frame slice inputs uploaded into [`OverlayPipelineSet`]'s pre-allocated GPU buffers.
pub struct OverlayUploadSlices<'a> {
    pub particles: &'a [ParticleInstance],
    pub props: &'a [GizmoVertex],
    pub gizmos: &'a [GizmoVertex],
}

/// Borrowed GPU buffer handles populated for the current frame by [`OverlayBufferPool::upload_frame`].
pub struct UploadedOverlayBuffers<'a> {
    pub particles: Option<&'a wgpu::Buffer>,
    pub props: Option<&'a wgpu::Buffer>,
    pub gizmos: Option<&'a wgpu::Buffer>,
}

/// Pre-allocated vertex buffer pool for per-frame particles, props, and `StagedTarget` gizmos.
pub struct OverlayBufferPool {
    particles: ReusableVertexBuffer,
    props: ReusableVertexBuffer,
    gizmos: ReusableVertexBuffer,
}

impl OverlayBufferPool {
    fn new(device: &wgpu::Device) -> Self {
        Self {
            particles: ReusableVertexBuffer::with_item_capacity::<ParticleInstance>(
                device,
                "stage_fx_particles",
                INITIAL_PARTICLE_CAP,
            ),
            props: ReusableVertexBuffer::with_item_capacity::<GizmoVertex>(
                device,
                "attached_props_3d",
                INITIAL_PROP_VERT_CAP,
            ),
            gizmos: ReusableVertexBuffer::with_item_capacity::<GizmoVertex>(
                device,
                "staged_gizmo_3d",
                INITIAL_GIZMO_VERT_CAP,
            ),
        }
    }

    /// Uploads per-frame particles, props, and gizmos into pre-allocated `VERTEX | COPY_DST` buffers.
    pub fn upload_frame<'a>(
        &'a mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slices: &OverlayUploadSlices<'_>,
    ) -> UploadedOverlayBuffers<'a> {
        UploadedOverlayBuffers {
            particles: self.particles.upload(device, queue, slices.particles),
            props: self.props.upload(device, queue, slices.props),
            gizmos: self.gizmos.upload(device, queue, slices.gizmos),
        }
    }
}

/// Particle, attached-prop, and `StagedTarget` X-Ray gizmo pipelines sharing `uniforms.scene`.
pub struct OverlayPipelineSet {
    /// Instanced `StageFx` particle pipeline.
    pub particle: wgpu::RenderPipeline,
    /// Particle bind group referencing `uniforms.scene`.
    pub particle_bg: wgpu::BindGroup,
    /// Depth-tested attached 3D prop pipeline.
    pub prop: wgpu::RenderPipeline,
    /// Always-on-top X-Ray 3D gizmo pipeline (`StagedTarget` only).
    pub gizmo: wgpu::RenderPipeline,
    /// Gizmo/prop bind group referencing `uniforms.scene`.
    pub gizmo_bg: wgpu::BindGroup,
    /// Resolved CIELAB token gizmo colors.
    pub palette: GizmoPalette,
    /// Disjoint reusable GPU buffer pool for per-frame overlay uploads.
    pub buffers: OverlayBufferPool,
}

impl OverlayPipelineSet {
    /// Builds all particle, prop, and `StagedTarget` gizmo pipelines and pre-allocates vertex buffers.
    #[must_use]
    pub fn new(device: &wgpu::Device, scene_buf: &wgpu::Buffer) -> Self {
        let (particle_bgl, particle) = create_particle_pipeline(device);
        let (gizmo_bgl, gizmo) = create_gizmo_pipeline(device, true);
        let (_, prop) = create_gizmo_pipeline(device, false);
        Self {
            particle,
            particle_bg: create_particle_bind_group(device, &particle_bgl, scene_buf),
            prop,
            gizmo,
            gizmo_bg: create_particle_bind_group(device, &gizmo_bgl, scene_buf),
            palette: GizmoPalette::from_embedded_tokens(),
            buffers: OverlayBufferPool::new(device),
        }
    }
}

fn create_gizmo_pipeline(
    device: &wgpu::Device,
    depth_always: bool,
) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    let mut ds = depth_stencil_state(!depth_always);
    if depth_always {
        ds.depth_compare = Some(wgpu::CompareFunction::Always);
    }
    create_simple_pipeline(
        device,
        SimplePipelineSpec {
            label: if depth_always {
                "gizmo_xray"
            } else {
                "prop_3d"
            },
            wgsl: GIZMO_WGSL,
            vs_entry: "vs_gizmo",
            fs_entry: "fs_gizmo",
            layout: gizmo_vertex_layout(),
            depth_stencil: ds,
        },
    )
}

const fn gizmo_vertex_layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRS: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![
        0 => Float32x3, 1 => Float32x4
    ];
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<GizmoVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRS,
    }
}

#[cfg(test)]
mod tests {
    use super::gizmo_vertex_layout;

    #[test]
    fn gizmo_vertex_layout_has_28_byte_stride() {
        assert_eq!(gizmo_vertex_layout().array_stride, 28);
    }
}
