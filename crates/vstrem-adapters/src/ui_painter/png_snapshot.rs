//! Headless offscreen `egui-wgpu` renderer exporting UI views directly to PNG snapshots.

use std::path::Path;

use egui::{Context, Pos2, RawInput, Rect, Vec2};
use egui_wgpu::wgpu::{
    Buffer, Color, CommandEncoderDescriptor, Device, LoadOp, MapMode, Operations, PollType, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, StoreOp, TextureViewDescriptor,
};
use egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor};
use vstrem_ui_layout::LayoutNode;
use vstrem_ui_theme::ResolvedTheme;

pub use super::png_wgpu::SnapshotConfig;
use super::png_wgpu::{
    BYTES_PER_PIXEL, OffscreenTarget, SNAPSHOT_FORMAT, copy_target_to_readback,
    create_offscreen_target, request_headless_device,
};
use super::sdf_callback::SdfRenderResources;
use crate::png_encode::encode_rgba_png;
use crate::renderer::block_on_wgpu;

/// Headless `egui-wgpu` offscreen renderer supporting `WGSL` SDF callbacks and PNG export.
pub struct HeadlessUiRenderer {
    device: Device,
    queue: Queue,
    renderer: Renderer,
}

impl HeadlessUiRenderer {
    /// Initializes a headless `egui-wgpu` device and `SdfRenderResources` pipeline.
    ///
    /// # Errors
    ///
    /// Returns an error string if no GPU or software fallback adapter is available.
    pub fn new() -> Result<Self, String> {
        let (device, queue) =
            block_on_wgpu(request_headless_device()).map_err(|e| e.to_string())??;
        let mut renderer = Renderer::new(&device, SNAPSHOT_FORMAT, RendererOptions::default());
        renderer
            .callback_resources
            .insert(SdfRenderResources::new(&device, SNAPSHOT_FORMAT));
        Ok(Self {
            device,
            queue,
            renderer,
        })
    }

    /// Synchronizes the 4 `WGSL` SDF uniform slots with `root` and `theme`.
    pub fn sync_sdf_layout(&self, root: &LayoutNode, theme: &ResolvedTheme) {
        if let Some(res) = self.renderer.callback_resources.get::<SdfRenderResources>() {
            res.sync_from_layout(&self.queue, root, theme);
        }
    }

    /// Synchronizes the 4 `WGSL` SDF uniform slots with `theme`.
    pub fn sync_sdf_theme(&self, theme: &ResolvedTheme) {
        if let Some(res) = self.renderer.callback_resources.get::<SdfRenderResources>() {
            res.sync_theme(&self.queue, theme);
        }
    }

    /// Renders an `egui` UI callback into tightly packed `RGBA8` pixels.
    ///
    /// # Errors
    ///
    /// Returns an error string if dimensions are zero or GPU buffer readback fails.
    pub fn render_rgba(
        &mut self,
        ctx: &Context,
        cfg: SnapshotConfig,
        mut run_ui: impl FnMut(&mut egui::Ui),
    ) -> Result<Vec<u8>, String> {
        if cfg.width == 0 || cfg.height == 0 {
            return Err("snapshot dimensions must be strictly positive".to_owned());
        }
        let size_f = Vec2::new(
            f32::from(u16::try_from(cfg.width).unwrap_or(u16::MAX)),
            f32::from(u16::try_from(cfg.height).unwrap_or(u16::MAX)),
        );
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size_f)),
            ..RawInput::default()
        };
        let mut warmup = ctx.run_ui(input.clone(), &mut run_ui);
        self.apply_textures(&warmup.textures_delta);
        warmup.textures_delta.clear();
        let mut output = ctx.run_ui(input, &mut run_ui);
        let tris = ctx.tessellate(output.shapes, 1.0);
        self.apply_textures(&output.textures_delta);
        let rgba = self.execute_pass(cfg, &tris)?;
        for id in &output.textures_delta.free {
            self.renderer.free_texture(id);
        }
        output.textures_delta.clear();
        Ok(rgba)
    }

    /// Renders an `egui` UI callback and writes a PNG image to `path`.
    ///
    /// # Errors
    ///
    /// Returns an error string if rendering, PNG encoding, or writing to disk fails.
    pub fn render_png_file(
        &mut self,
        ctx: &Context,
        cfg: SnapshotConfig,
        path: &Path,
        run_ui: impl FnMut(&mut egui::Ui),
    ) -> Result<(), String> {
        let rgba = self.render_rgba(ctx, cfg, run_ui)?;
        let png = encode_rgba_png(cfg.width, cfg.height, &rgba)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create snapshot dir {}: {e}", parent.display()))?;
        }
        std::fs::write(path, png).map_err(|e| format!("write png {}: {e}", path.display()))
    }

    fn apply_textures(&mut self, delta: &egui::TexturesDelta) {
        for (id, list) in &delta.set {
            for img in list {
                self.renderer
                    .update_texture(&self.device, &self.queue, *id, img);
            }
        }
    }

    fn execute_pass(
        &mut self,
        cfg: SnapshotConfig,
        tris: &[egui::ClippedPrimitive],
    ) -> Result<Vec<u8>, String> {
        let screen = ScreenDescriptor {
            size_in_pixels: [cfg.width, cfg.height],
            pixels_per_point: 1.0,
        };
        let target: OffscreenTarget = create_offscreen_target(&self.device, cfg);
        let view = target
            .texture
            .create_view(&TextureViewDescriptor::default());
        let mut enc = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("storybook_snapshot_enc"),
            });
        let extra =
            self.renderer
                .update_buffers(&self.device, &self.queue, &mut enc, tris, &screen);
        let clear = Color {
            r: cfg.clear_rgba[0],
            g: cfg.clear_rgba[1],
            b: cfg.clear_rgba[2],
            a: cfg.clear_rgba[3],
        };
        let pass = enc.begin_render_pass(&RenderPassDescriptor {
            label: Some("storybook_snapshot_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(clear),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.renderer
            .render(&mut pass.forget_lifetime(), tris, &screen);
        copy_target_to_readback(&mut enc, &target, cfg);
        self.queue
            .submit(extra.into_iter().chain(std::iter::once(enc.finish())));
        self.readback_rows(&target.readback, cfg, target.padded_row)
    }

    fn readback_rows(
        &self,
        buf: &Buffer,
        cfg: SnapshotConfig,
        padded_row: u32,
    ) -> Result<Vec<u8>, String> {
        let slice = buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(MapMode::Read, move |res| {
            if tx.send(res).is_err() {
                tracing::trace!("snapshot_map_receiver_dropped");
            }
        });
        if let Err(err) = self.device.poll(PollType::wait_indefinitely()) {
            return Err(format!("poll device: {err}"));
        }
        rx.recv()
            .map_err(|e| format!("map channel: {e}"))?
            .map_err(|e| format!("map buffer: {e}"))?;
        let mapped = slice
            .get_mapped_range()
            .map_err(|e| format!("mapped range: {e}"))?;
        let unpadded = usize::try_from(cfg.width * BYTES_PER_PIXEL).unwrap_or(0);
        let padded = usize::try_from(padded_row).unwrap_or(0);
        let mut out = Vec::with_capacity(unpadded * usize::try_from(cfg.height).unwrap_or(0));
        for row in 0..usize::try_from(cfg.height).unwrap_or(0) {
            let start = row * padded;
            out.extend_from_slice(&mapped[start..start + unpadded]);
        }
        drop(mapped);
        buf.unmap();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use egui::Context;

    use super::{HeadlessUiRenderer, SnapshotConfig};

    #[test]
    fn headless_renderer_rejects_zero_dimensions_and_renders_rgba() -> Result<(), String> {
        let Ok(mut renderer) = HeadlessUiRenderer::new() else {
            return Ok(());
        };
        let ctx = Context::default();
        let zero = SnapshotConfig {
            width: 0,
            height: 16,
            clear_rgba: [0.0, 0.0, 0.0, 1.0],
        };
        assert!(renderer.render_rgba(&ctx, zero, |_| {}).is_err());

        let cfg = SnapshotConfig {
            width: 16,
            height: 16,
            clear_rgba: [0.0, 0.0, 0.0, 1.0],
        };
        let rgba = renderer.render_rgba(&ctx, cfg, |ui| {
            ui.label("Snapshot");
        })?;
        assert_eq!(rgba.len(), 16 * 16 * 4);
        assert!(rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
        Ok(())
    }
}
