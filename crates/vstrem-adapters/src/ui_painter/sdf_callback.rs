//! `egui_wgpu::CallbackTrait` rendering the 4 `WGSL` SDF primitives crisply at any DPI.

use egui::PaintCallback;
use egui_wgpu::wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, BlendState, Buffer, BufferBindingType, BufferDescriptor,
    BufferUsages, ColorTargetState, ColorWrites, Device, FragmentState, MultisampleState,
    PipelineCompilationOptions, PipelineLayoutDescriptor, PrimitiveState, Queue, RenderPass,
    RenderPipeline, RenderPipelineDescriptor, ShaderModuleDescriptor, ShaderSource, ShaderStages,
    TextureFormat, VertexState,
};
use egui_wgpu::{Callback, CallbackResources, CallbackTrait};

use super::sdf_shaders::{SDF_WGSL_SOURCE, SdfUniforms};

/// GPU pipeline & uniform resources cached inside `egui_wgpu::CallbackResources`.
pub struct SdfRenderResources {
    pipeline: RenderPipeline,
    bind_group_layout: BindGroupLayout,
    uniform_buffer: Buffer,
    bind_group: BindGroup,
}

fn create_sdf_pipeline(
    device: &Device,
    bind_group_layout: &BindGroupLayout,
    target_format: TextureFormat,
) -> RenderPipeline {
    let shader = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("vstrem_sdf_wgsl"),
        source: ShaderSource::Wgsl(SDF_WGSL_SOURCE.into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some("vstrem_sdf_layout"),
        bind_group_layouts: &[Some(bind_group_layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("vstrem_sdf_pipeline"),
        layout: Some(&pipeline_layout),
        vertex: VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: PipelineCompilationOptions::default(),
            buffers: &[],
        },
        fragment: Some(FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: PipelineCompilationOptions::default(),
            targets: &[Some(ColorTargetState {
                format: target_format,
                blend: Some(BlendState::ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })],
        }),
        primitive: PrimitiveState::default(),
        depth_stencil: None,
        multisample: MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

impl SdfRenderResources {
    /// Compiles `SDF_WGSL_SOURCE` and initializes the `wgpu` SDF render pipeline.
    #[must_use]
    pub fn new(device: &Device, target_format: TextureFormat) -> Self {
        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("vstrem_sdf_bgl"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline = create_sdf_pipeline(device, &bind_group_layout, target_format);
        let uniform_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("vstrem_sdf_uniforms"),
            size: std::mem::size_of::<SdfUniforms>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("vstrem_sdf_bg"),
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });
        Self {
            pipeline,
            bind_group_layout,
            uniform_buffer,
            bind_group,
        }
    }

    /// Uploads a new [`SdfUniforms`] payload into the GPU uniform buffer.
    pub fn write_uniforms(&self, queue: &Queue, uniforms: &SdfUniforms) {
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(uniforms));
    }

    /// Returns the bind group layout for external inspection.
    #[must_use]
    pub const fn bind_group_layout(&self) -> &BindGroupLayout {
        &self.bind_group_layout
    }
}

/// `egui_wgpu` paint callback for a single SDF widget quad.
#[derive(Debug, Clone, Copy)]
pub struct SdfPaintCallback {
    /// Uniform payload for this SDF quad.
    pub uniforms: SdfUniforms,
}

impl SdfPaintCallback {
    /// Wraps this callback into an `egui::PaintCallback` for `rect`.
    #[must_use]
    pub fn into_paint_callback(self, rect: egui::Rect) -> PaintCallback {
        Callback::new_paint_callback(rect, self)
    }
}

impl CallbackTrait for SdfPaintCallback {
    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(res) = resources.get::<SdfRenderResources>() {
            render_pass.set_pipeline(&res.pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.draw(0..6, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SdfPaintCallback;
    use crate::ui_painter::sdf_shaders::SdfUniforms;

    #[test]
    fn creates_paint_callback_for_rect() {
        let cb = SdfPaintCallback {
            uniforms: SdfUniforms {
                color_a: [0.0, 0.1, 0.2, 1.0],
                color_b: [0.0, 0.2, 0.3, 1.0],
                accent: [0.1, 0.6, 0.6, 1.0],
                params: [16.0, 0.0, 0.0, 0.0],
            },
        };
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(64.0, 64.0));
        let paint_cb = cb.into_paint_callback(rect);
        assert_eq!(paint_cb.rect, rect);
    }
}
