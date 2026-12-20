//! `egui_wgpu::CallbackTrait` rendering the 4 `WGSL` SDF primitives crisply at any DPI.

use std::collections::BTreeMap;
use std::sync::RwLock;

use egui::PaintCallback;
use egui_wgpu::wgpu::{
    BindGroupLayout, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType,
    BufferBindingType, Device, Queue, RenderPass, RenderPipeline, ShaderStages, TextureFormat,
};
use egui_wgpu::{Callback, CallbackResources, CallbackTrait};
use vstrem_ui_layout::{LayoutNode, WidgetId};
use vstrem_ui_theme::{ResolvedTheme, ThemeColor};

use super::sdf_shaders::{
    SdfShaderKind, SdfUniforms, UniformSlot, create_sdf_pipeline, create_uniform_slot,
};
use super::sdf_uniforms::{build_sdf_uniforms, collect_widget_sdf_uniforms};

const ALL_KINDS: [SdfShaderKind; 4] = [
    SdfShaderKind::AlphaCheckerboard,
    SdfShaderKind::CielabRadialPicker,
    SdfShaderKind::OrbitalDirectionSphere,
    SdfShaderKind::SpringSpeedCurve,
];
const PER_WIDGET_POOL: usize = 16;

/// GPU pipeline, 4 fallback kind slots, and a pool of per-`WidgetId` uniform slots cached in `CallbackResources`.
pub struct SdfRenderResources {
    pipeline: RenderPipeline,
    bind_group_layout: BindGroupLayout,
    slots: [UniformSlot; 4],
    widget_slots: Vec<UniformSlot>,
    widget_index: RwLock<BTreeMap<WidgetId, usize>>,
}

const fn kind_index(kind: SdfShaderKind) -> usize {
    match kind {
        SdfShaderKind::AlphaCheckerboard => 0,
        SdfShaderKind::CielabRadialPicker => 1,
        SdfShaderKind::OrbitalDirectionSphere => 2,
        SdfShaderKind::SpringSpeedCurve => 3,
    }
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
            create_uniform_slot(device, &bind_group_layout),
            create_uniform_slot(device, &bind_group_layout),
            create_uniform_slot(device, &bind_group_layout),
            create_uniform_slot(device, &bind_group_layout),
        ];
        let widget_slots = (0..PER_WIDGET_POOL)
            .map(|_| create_uniform_slot(device, &bind_group_layout))
            .collect();
        Self {
            pipeline,
            bind_group_layout,
            slots,
            widget_slots,
            widget_index: RwLock::new(BTreeMap::new()),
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

    /// Synchronizes all 4 fallback SDF slots and per-`WidgetId` slots with the active layout and theme.
    pub fn sync_from_layout(&self, queue: &Queue, root: &LayoutNode, theme: &ResolvedTheme) {
        for (idx, kind) in ALL_KINDS.into_iter().enumerate() {
            let kind_f32 = f32::from(u8::try_from(idx).unwrap_or(0));
            let uniforms = build_sdf_uniforms(kind, root, theme, kind_f32);
            self.write_uniforms(queue, kind, &uniforms);
        }
        let entries = collect_widget_sdf_uniforms(root, theme);
        if let Ok(mut map) = self.widget_index.write() {
            map.clear();
            for (slot_idx, (wid, uniforms)) in entries.into_iter().take(PER_WIDGET_POOL).enumerate()
            {
                queue.write_buffer(
                    &self.widget_slots[slot_idx].buffer,
                    0,
                    bytemuck::bytes_of(&uniforms),
                );
                map.insert(wid, slot_idx);
            }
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
    /// SDF primitive kind selecting the fallback GPU uniform slot.
    pub kind: SdfShaderKind,
    /// Optional widget identifier keying an independent per-widget uniform slot.
    pub widget_id: Option<WidgetId>,
}

impl SdfPaintCallback {
    /// Creates a fallback callback sharing the per-kind uniform slot.
    #[must_use]
    pub const fn new(kind: SdfShaderKind) -> Self {
        Self {
            kind,
            widget_id: None,
        }
    }

    /// Creates a callback referencing the per-widget uniform slot keyed by `widget_id`.
    #[must_use]
    pub const fn for_widget(kind: SdfShaderKind, widget_id: WidgetId) -> Self {
        Self {
            kind,
            widget_id: Some(widget_id),
        }
    }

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
            let slot_idx = self.widget_id.and_then(|wid| {
                res.widget_index
                    .read()
                    .ok()
                    .and_then(|m| m.get(&wid).copied())
            });
            let bg = slot_idx.map_or_else(
                || &res.slots[kind_index(self.kind)].bind_group,
                |idx| &res.widget_slots[idx].bind_group,
            );
            render_pass.set_pipeline(&res.pipeline);
            render_pass.set_bind_group(0, bg, &[]);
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
        let cb = SdfPaintCallback::new(SdfShaderKind::AlphaCheckerboard);
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(64.0, 64.0));
        let paint_cb = cb.into_paint_callback(rect);
        assert_eq!(paint_cb.rect, rect);
    }
}
