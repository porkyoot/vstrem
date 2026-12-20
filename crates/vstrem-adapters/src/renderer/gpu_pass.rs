//! Offscreen `wgpu` VRM + particle render pass encoder.

use vstrem_domain::AppState;

use super::gizmo_primitives::GizmoVertex;
use super::gpu_mesh::GpuMesh;
use super::gpu_pipelines::{MeshPipelineKind, VrmPipelineSet};
use super::gpu_readback::OffscreenTargets;
use super::gpu_types::create_init_buf;
use super::uniforms::build_particle_instances;

struct VrmPassInput<'a> {
    pipelines: &'a VrmPipelineSet,
    meshes: &'a [GpuMesh],
}

struct ParticlePassInput<'a> {
    pipeline: &'a wgpu::RenderPipeline,
    bind_group: &'a wgpu::BindGroup,
    buffer: Option<&'a wgpu::Buffer>,
    count: u32,
}

struct GizmoDrawInput<'a> {
    prop_pipeline: &'a wgpu::RenderPipeline,
    gizmo_pipeline: &'a wgpu::RenderPipeline,
    bind_group: &'a wgpu::BindGroup,
    prop_buf: Option<&'a wgpu::Buffer>,
    prop_count: u32,
    gizmo_buf: Option<&'a wgpu::Buffer>,
    gizmo_count: u32,
}

/// Borrowed pipeline/mesh/state bundle for [`submit_offscreen_frame`].
pub struct OffscreenSubmitCtx<'a> {
    pub pipelines: &'a VrmPipelineSet,
    pub meshes: &'a [GpuMesh],
    pub particle_pipeline: &'a wgpu::RenderPipeline,
    pub particle_bg: &'a wgpu::BindGroup,
    pub prop_pipeline: &'a wgpu::RenderPipeline,
    pub gizmo_pipeline: &'a wgpu::RenderPipeline,
    pub gizmo_bg: &'a wgpu::BindGroup,
    pub prop_verts: &'a [GizmoVertex],
    pub gizmo_verts: &'a [GizmoVertex],
    pub state: &'a AppState,
}

fn upload_vertex_slice<T: bytemuck::Pod>(
    device: &wgpu::Device,
    label: &str,
    items: &[T],
) -> Option<wgpu::Buffer> {
    (!items.is_empty()).then(|| {
        create_init_buf(
            device,
            label,
            bytemuck::cast_slice(items),
            wgpu::BufferUsages::VERTEX,
        )
    })
}

/// Uploads `StageFx` particles + props/gizmos, encodes VRM + overlay passes, and submits to `queue`.
pub fn submit_offscreen_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    targets: &OffscreenTargets,
    pass_ctx: &OffscreenSubmitCtx<'_>,
) {
    let particles = build_particle_instances(pass_ctx.state);
    let particle_buf = upload_vertex_slice(device, "stage_fx_particles", &particles);
    let prop_buf = upload_vertex_slice(device, "attached_props_3d", pass_ctx.prop_verts);
    let gizmo_buf = upload_vertex_slice(device, "staged_gizmo_3d", pass_ctx.gizmo_verts);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("vstrem_offscreen_enc"),
    });
    encode_offscreen_pass(
        &mut encoder,
        targets,
        &VrmPassInput {
            pipelines: pass_ctx.pipelines,
            meshes: pass_ctx.meshes,
        },
        &ParticlePassInput {
            pipeline: pass_ctx.particle_pipeline,
            bind_group: pass_ctx.particle_bg,
            buffer: particle_buf.as_ref(),
            count: u32::try_from(particles.len()).unwrap_or(0),
        },
    );
    draw_props_and_gizmos(
        &mut encoder,
        targets,
        &GizmoDrawInput {
            prop_pipeline: pass_ctx.prop_pipeline,
            gizmo_pipeline: pass_ctx.gizmo_pipeline,
            bind_group: pass_ctx.gizmo_bg,
            prop_buf: prop_buf.as_ref(),
            prop_count: u32::try_from(pass_ctx.prop_verts.len()).unwrap_or(0),
            gizmo_buf: gizmo_buf.as_ref(),
            gizmo_count: u32::try_from(pass_ctx.gizmo_verts.len()).unwrap_or(0),
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
}

fn draw_props_and_gizmos(
    encoder: &mut wgpu::CommandEncoder,
    targets: &OffscreenTargets,
    g: &GizmoDrawInput<'_>,
) {
    if g.prop_count == 0 && g.gizmo_count == 0 {
        return;
    }
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("vstrem_gizmo_pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &targets.color_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &targets.depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    if let Some(buf) = g.prop_buf
        && g.prop_count > 0
    {
        pass.set_pipeline(g.prop_pipeline);
        pass.set_bind_group(0, g.bind_group, &[]);
        pass.set_vertex_buffer(0, buf.slice(..));
        pass.draw(0..g.prop_count, 0..1);
    }
    if let Some(buf) = g.gizmo_buf
        && g.gizmo_count > 0
    {
        pass.set_pipeline(g.gizmo_pipeline);
        pass.set_bind_group(0, g.bind_group, &[]);
        pass.set_vertex_buffer(0, buf.slice(..));
        pass.draw(0..g.gizmo_count, 0..1);
    }
}

fn encode_offscreen_pass(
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

#[cfg(test)]
mod tests {
    use vstrem_domain::AppState;

    use crate::renderer::uniforms::build_particle_instances;

    #[test]
    fn empty_stage_fx_produces_zero_particle_instances() {
        assert!(build_particle_instances(&AppState::default()).is_empty());
    }
}
