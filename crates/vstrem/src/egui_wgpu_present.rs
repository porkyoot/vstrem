//! `egui-wgpu` render pass and frame presentation helpers for Storybook and Studio.

use egui_wgpu::ScreenDescriptor;
use egui_wgpu::wgpu::{
    self, Color, CommandEncoderDescriptor, LoadOp, Operations, RenderPassColorAttachment,
    RenderPassDescriptor, StoreOp, TextureView,
};
use vstrem_adapters::ui_painter::SdfRenderResources;
use vstrem_ui_theme::ResolvedTheme;
use winit::window::Window;

use crate::egui_wgpu_init::EguiWgpuBundle;

/// Inputs for [`present_egui_frame`].
pub struct PresentFrame<'a> {
    /// Target `winit` window.
    pub window: &'a Window,
    /// Declarative layout tree for SDF quad synchronization.
    pub root: &'a vstrem_ui_layout::LayoutNode,
    /// Resolved Solarized theme.
    pub theme: &'a ResolvedTheme,
    /// `egui` tessellation and texture delta output.
    pub output: egui::FullOutput,
}

/// Computes the linear sRGB clear color for a resolved Solarized theme.
#[must_use]
pub fn theme_clear_color(theme: &ResolvedTheme) -> Color {
    let bg = theme.surfaces.level0_canvas.to_linear_rgba(1.0);
    Color {
        r: f64::from(bg[0]),
        g: f64::from(bg[1]),
        b: f64::from(bg[2]),
        a: 1.0,
    }
}

fn record_egui_pass(
    bundle: &mut EguiWgpuBundle,
    view: &TextureView,
    theme: &ResolvedTheme,
    tris: &[egui::ClippedPrimitive],
) -> wgpu::CommandBuffer {
    let screen = ScreenDescriptor {
        size_in_pixels: [bundle.config.width, bundle.config.height],
        pixels_per_point: bundle.egui_ctx.pixels_per_point(),
    };
    let mut enc = bundle
        .device
        .create_command_encoder(&CommandEncoderDescriptor {
            label: Some("egui_wgpu_enc"),
        });
    let extra =
        bundle
            .egui_wgpu
            .update_buffers(&bundle.device, &bundle.queue, &mut enc, tris, &screen);
    let pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("egui_wgpu_pass"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(theme_clear_color(theme)),
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    bundle
        .egui_wgpu
        .render(&mut pass.forget_lifetime(), tris, &screen);
    bundle.queue.submit(extra);
    enc.finish()
}

/// Tessellates, uploads textures, syncs SDF quads, and presents an `egui` frame.
pub fn present_egui_frame(bundle: &mut EguiWgpuBundle, mut frame: PresentFrame<'_>) {
    bundle.egui_winit.handle_platform_output(
        frame.window,
        std::mem::take(&mut frame.output.platform_output),
    );
    let ppp = bundle.egui_ctx.pixels_per_point();
    let tris = bundle
        .egui_ctx
        .tessellate(std::mem::take(&mut frame.output.shapes), ppp);
    for (id, deltas) in &frame.output.textures_delta.set {
        for delta in deltas {
            bundle
                .egui_wgpu
                .update_texture(&bundle.device, &bundle.queue, *id, delta);
        }
    }
    if let wgpu::CurrentSurfaceTexture::Success(tex)
    | wgpu::CurrentSurfaceTexture::Suboptimal(tex) = bundle.surface.get_current_texture()
    {
        if let Some(sdf) = bundle
            .egui_wgpu
            .callback_resources
            .get::<SdfRenderResources>()
        {
            sdf.sync_from_layout(&bundle.queue, frame.root, frame.theme);
        }
        let view = tex
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let cmd = record_egui_pass(bundle, &view, frame.theme, &tris);
        bundle.queue.submit(std::iter::once(cmd));
        bundle.queue.present(tex);
    }
    for id in &frame.output.textures_delta.free {
        bundle.egui_wgpu.free_texture(id);
    }
    frame.output.textures_delta.clear();
}

#[cfg(test)]
mod tests {
    use vstrem_domain::ThemeMode;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_theme::ResolvedTheme;

    use super::theme_clear_color;

    #[test]
    fn computes_linear_clear_color_from_theme() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let dark = theme_clear_color(&ResolvedTheme::resolve(ThemeMode::SolarizedDark, &p, &d));
        let light = theme_clear_color(&ResolvedTheme::resolve(ThemeMode::SolarizedLight, &p, &d));
        assert!(light.r > dark.r);
        Ok(())
    }
}
