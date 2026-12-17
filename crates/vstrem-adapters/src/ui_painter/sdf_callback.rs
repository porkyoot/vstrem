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
use vstrem_tokens::LabColor;
use vstrem_ui_layout::LayoutNode;
use vstrem_ui_theme::{ResolvedTheme, ThemeColor};

use super::sdf_shaders::{SDF_WGSL_SOURCE, SdfShaderKind, SdfUniforms};

fn find_picker_lab(node: &LayoutNode) -> Option<LabColor> {
    match node {
        LayoutNode::Container { children, .. } => children.iter().find_map(find_picker_lab),
        LayoutNode::TonalInspectorCard(card) => card.children.iter().find_map(find_picker_lab),
        LayoutNode::CielabRadialColorPicker(p) => Some(p.staged_color),
        _ => None,
    }
}

const ALL_KINDS: [SdfShaderKind; 4] = [
    SdfShaderKind::AlphaCheckerboard,
    SdfShaderKind::CielabRadialPicker,
    SdfShaderKind::OrbitalDirectionSphere,
    SdfShaderKind::SpringSpeedCurve,
];

struct UniformSlot {
    buffer: Buffer,
    bind_group: BindGroup,
}

/// GPU pipeline & 4 dedicated per-shader uniform slots cached inside `egui_wgpu::CallbackResources`.
pub struct SdfRenderResources {
    pipeline: RenderPipeline,
    bind_group_layout: BindGroupLayout,
    slots: [UniformSlot; 4],
}

const fn kind_index(kind: SdfShaderKind) -> usize {
    match kind {
        SdfShaderKind::AlphaCheckerboard => 0,
        SdfShaderKind::CielabRadialPicker => 1,
        SdfShaderKind::OrbitalDirectionSphere => 2,
        SdfShaderKind::SpringSpeedCurve => 3,
    }
}

fn create_slot(device: &Device, layout: &BindGroupLayout) -> UniformSlot {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("vstrem_sdf_uniforms"),
        size: std::mem::size_of::<SdfUniforms>() as u64,
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_group = device.create_bind_group(&BindGroupDescriptor {
        label: Some("vstrem_sdf_bg"),
        layout,
        entries: &[BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    UniformSlot { buffer, bind_group }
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
    /// Compiles `SDF_WGSL_SOURCE` and initializes the 4 per-shader `wgpu` SDF slots.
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
        let slots = [
            create_slot(device, &bind_group_layout),
            create_slot(device, &bind_group_layout),
            create_slot(device, &bind_group_layout),
            create_slot(device, &bind_group_layout),
        ];
        Self {
            pipeline,
            bind_group_layout,
            slots,
        }
    }

    /// Uploads a new [`SdfUniforms`] payload into the slot for `kind`.
    pub fn write_uniforms(&self, queue: &Queue, kind: SdfShaderKind, uniforms: &SdfUniforms) {
        queue.write_buffer(
            &self.slots[kind_index(kind)].buffer,
            0,
            bytemuck::bytes_of(uniforms),
        );
    }

    /// Synchronizes all 4 SDF uniform slots with the active [`ResolvedTheme`] and layout state.
    pub fn sync_from_layout(&self, queue: &Queue, root: &LayoutNode, theme: &ResolvedTheme) {
        let primary = ThemeColor::from_lab(theme.palette.primary);
        let picker_lab = find_picker_lab(root).unwrap_or(theme.palette.primary);
        for (idx, kind) in ALL_KINDS.into_iter().enumerate() {
            let kind_f32 = f32::from(u8::try_from(idx).unwrap_or(0));
            let params = match kind {
                SdfShaderKind::CielabRadialPicker => {
                    [picker_lab.l(), picker_lab.a(), picker_lab.b(), kind_f32]
                }
                SdfShaderKind::OrbitalDirectionSphere => [0.45, 0.35, 0.0, kind_f32],
                SdfShaderKind::SpringSpeedCurve => [320.0, 0.80, 0.0, kind_f32],
                SdfShaderKind::AlphaCheckerboard => [16.0, 0.0, 0.0, kind_f32],
            };
            let uniforms = SdfUniforms {
                color_a: theme.surfaces.checker_a.to_linear_rgba(1.0),
                color_b: theme.surfaces.checker_b.to_linear_rgba(1.0),
                accent: primary.to_linear_rgba(1.0),
                params,
            };
            self.write_uniforms(queue, kind, &uniforms);
        }
    }

    /// Synchronizes all 4 SDF uniform slots with the active [`ResolvedTheme`].
    pub fn sync_theme(&self, queue: &Queue, theme: &ResolvedTheme) {
        let primary = ThemeColor::from_lab(theme.palette.primary);
        for (idx, kind) in ALL_KINDS.into_iter().enumerate() {
            let kind_f32 = f32::from(u8::try_from(idx).unwrap_or(0));
            let uniforms = SdfUniforms {
                color_a: theme.surfaces.checker_a.to_linear_rgba(1.0),
                color_b: theme.surfaces.checker_b.to_linear_rgba(1.0),
                accent: primary.to_linear_rgba(1.0),
                params: [theme.palette.primary.l(), 0.76, 0.0, kind_f32],
            };
            self.write_uniforms(queue, kind, &uniforms);
        }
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
    /// SDF primitive kind selecting the dedicated GPU uniform slot.
    pub kind: SdfShaderKind,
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
            render_pass.set_bind_group(0, &res.slots[kind_index(self.kind)].bind_group, &[]);
            render_pass.draw(0..6, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SdfPaintCallback;
    use crate::ui_painter::sdf_shaders::SdfShaderKind;

    #[test]
    fn creates_paint_callback_for_rect() {
        let cb = SdfPaintCallback {
            kind: SdfShaderKind::AlphaCheckerboard,
        };
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(64.0, 64.0));
        let paint_cb = cb.into_paint_callback(rect);
        assert_eq!(paint_cb.rect, rect);
    }
}
