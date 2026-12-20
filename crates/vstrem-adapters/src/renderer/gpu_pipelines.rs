//! `wgpu` render pipeline construction helpers for [`VrmRenderer`].

pub use super::pipeline_set::{MeshPipelineKind, VrmPipelineSet, depth_stencil_state};
use super::shaders::{PARTICLE_WGSL, VRM_MTOON_WGSL};
use super::uniforms::{GpuVertex, ParticleInstance};

const VRM_BGL_ENTRIES: [wgpu::BindGroupLayoutEntry; 9] = [
    uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
    uniform_entry(1, wgpu::ShaderStages::VERTEX),
    uniform_entry(2, wgpu::ShaderStages::VERTEX),
    wgpu::BindGroupLayoutEntry {
        binding: 3,
        visibility: wgpu::ShaderStages::VERTEX,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    },
    texture_entry(4),
    wgpu::BindGroupLayoutEntry {
        binding: 5,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    },
    texture_entry(6),
    texture_entry(7),
    texture_entry(8),
];

struct PipelineSpec<'a> {
    label: &'a str,
    wgsl: &'a str,
    vs_entry: &'a str,
    fs_entry: &'a str,
    vertex_buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    color_format: wgpu::TextureFormat,
    depth_stencil: Option<wgpu::DepthStencilState>,
    cull_mode: Option<wgpu::Face>,
}

/// Creates the shared VRM bind group layout and all 4 `(depth_write, cull_mode)` `MToon` pipelines.
#[must_use]
pub fn create_vrm_pipeline_set(device: &wgpu::Device) -> (wgpu::BindGroupLayout, VrmPipelineSet) {
    let (bgl, opaque_culled) = build_vrm_variant(device, MeshPipelineKind::OpaqueCulled);
    let (_, opaque_double) = build_vrm_variant(device, MeshPipelineKind::OpaqueDoubleSided);
    let (_, blend_culled) = build_vrm_variant(device, MeshPipelineKind::BlendCulled);
    let (_, blend_double) = build_vrm_variant(device, MeshPipelineKind::BlendDoubleSided);
    (
        bgl,
        VrmPipelineSet {
            opaque_culled,
            opaque_double,
            blend_culled,
            blend_double,
        },
    )
}

fn build_vrm_variant(
    device: &wgpu::Device,
    kind: MeshPipelineKind,
) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    build_pipeline_pair(
        device,
        &VRM_BGL_ENTRIES,
        &PipelineSpec {
            label: "vrm_mtoon",
            wgsl: VRM_MTOON_WGSL,
            vs_entry: "vs_main",
            fs_entry: "fs_main",
            vertex_buffers: &[Some(vrm_vertex_layout())],
            color_format: wgpu::TextureFormat::Rgba8UnormSrgb,
            depth_stencil: Some(depth_stencil_state(kind.depth_write())),
            cull_mode: kind.cull_mode(),
        },
    )
}

/// Creates the instanced `StageFxSystem` particle pipeline.
#[must_use]
pub fn create_particle_pipeline(
    device: &wgpu::Device,
) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    let entries = [uniform_entry(0, wgpu::ShaderStages::VERTEX)];
    build_pipeline_pair(
        device,
        &entries,
        &PipelineSpec {
            label: "particle",
            wgsl: PARTICLE_WGSL,
            vs_entry: "vs_particle",
            fs_entry: "fs_particle",
            vertex_buffers: &[Some(particle_instance_layout())],
            color_format: wgpu::TextureFormat::Rgba8UnormSrgb,
            depth_stencil: Some(depth_stencil_state(false)),
            cull_mode: None,
        },
    )
}

/// Descriptor for [`create_simple_pipeline`].
pub struct SimplePipelineSpec<'a> {
    pub label: &'a str,
    pub wgsl: &'a str,
    pub vs_entry: &'a str,
    pub fs_entry: &'a str,
    pub layout: wgpu::VertexBufferLayout<'a>,
    pub depth_stencil: wgpu::DepthStencilState,
}

/// Creates a single-uniform vertex/fragment pipeline with custom vertex layout and depth state.
#[must_use]
pub fn create_simple_pipeline(
    device: &wgpu::Device,
    spec: SimplePipelineSpec<'_>,
) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    let entries = [uniform_entry(0, wgpu::ShaderStages::VERTEX)];
    build_pipeline_pair(
        device,
        &entries,
        &PipelineSpec {
            label: spec.label,
            wgsl: spec.wgsl,
            vs_entry: spec.vs_entry,
            fs_entry: spec.fs_entry,
            vertex_buffers: &[Some(spec.layout)],
            color_format: wgpu::TextureFormat::Rgba8UnormSrgb,
            depth_stencil: Some(spec.depth_stencil),
            cull_mode: None,
        },
    )
}

fn build_pipeline_pair(
    device: &wgpu::Device,
    entries: &[wgpu::BindGroupLayoutEntry],
    spec: &PipelineSpec<'_>,
) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(spec.label),
        entries,
    });
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(spec.label),
        source: wgpu::ShaderSource::Wgsl(spec.wgsl.into()),
    });
    let pipe_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(spec.label),
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(spec.label),
        layout: Some(&pipe_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some(spec.vs_entry),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: spec.vertex_buffers,
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some(spec.fs_entry),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: spec.color_format,
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: spec.cull_mode,
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: spec.depth_stencil.clone(),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });
    (bgl, pipeline)
}

const fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

const fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

const fn vrm_vertex_layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
        0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32x4, 4 => Float32x4
    ];
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<GpuVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRS,
    }
}

const fn particle_instance_layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRS: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![
        0 => Float32x4, 1 => Float32x4
    ];
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<ParticleInstance>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATTRS,
    }
}

#[cfg(test)]
mod tests {
    use super::{depth_stencil_state, particle_instance_layout, vrm_vertex_layout};

    #[test]
    fn vertex_and_depth_descriptors_have_valid_strides() {
        assert!(vrm_vertex_layout().array_stride >= 48);
        assert_eq!(particle_instance_layout().array_stride, 32);
        assert_eq!(depth_stencil_state(true).depth_write_enabled, Some(true));
    }
}
