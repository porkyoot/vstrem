//! `wgpu` overlay pipeline set (`particle`, `prop_3d`, and `StagedTarget` `gizmo_xray`).

use super::gizmo_primitives::{GizmoPalette, GizmoVertex};
use super::gpu_pipelines::{SimplePipelineSpec, create_particle_pipeline, create_simple_pipeline};
use super::gpu_types::create_particle_bind_group;
use super::pipeline_set::depth_stencil_state;
use super::shaders::GIZMO_WGSL;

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
}

impl OverlayPipelineSet {
    /// Builds all particle, prop, and `StagedTarget` gizmo pipelines sharing `scene_buf`.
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
