//! `egui-wgpu` pass submission, tree building, and headless device acquisition for `StudioFrameDriver`.

use egui::{Context, FullOutput, Pos2, RawInput, Rect, Vec2};
use egui_wgpu::{Renderer as EguiWgpuRenderer, ScreenDescriptor};
use vstrem_adapters::ui_painter::SdfRenderResources;
use vstrem_ui_layout::LayoutNode;
use vstrem_ui_theme::ResolvedTheme;

use crate::actor::HeadlessActor;
use crate::egui_wgpu_present::theme_clear_color;
use crate::studio_screen::build_live_studio_tree;

/// Output of one headless frame rendered by `StudioFrameDriver::step_headless`.
pub struct StudioFrameResult {
    /// Solved `taffy` layout for coordinate lookup in E2E tests.
    pub solved: vstrem_ui_layout::SolvedLayout,
    /// Tightly packed composite `RGBA8` UI + 3D viewport pixels (`width * height * 4`).
    pub rgba: Vec<u8>,
    /// Composite width in pixels.
    pub width: u32,
    /// Composite height in pixels.
    pub height: u32,
}

/// Borrowed GPU + UI context for [`submit_studio_egui_pass`].
pub struct EguiPassHost<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub egui_ctx: &'a Context,
    pub egui_wgpu: &'a mut EguiWgpuRenderer,
    pub size: (u32, u32),
}

/// Target surface view and declarative scene inputs for [`submit_studio_egui_pass`].
pub struct EguiPassScene<'a> {
    pub view: &'a wgpu::TextureView,
    pub root: &'a LayoutNode,
    pub theme: &'a ResolvedTheme,
}

/// Tessellates, uploads textures, syncs SDF uniforms, and submits one `egui-wgpu` pass.
pub fn submit_studio_egui_pass(
    host: &mut EguiPassHost<'_>,
    scene: &EguiPassScene<'_>,
    mut output: FullOutput,
) {
    let ppp = host.egui_ctx.pixels_per_point();
    let tris = host
        .egui_ctx
        .tessellate(std::mem::take(&mut output.shapes), ppp);
    for (id, deltas) in &output.textures_delta.set {
        for delta in deltas {
            host.egui_wgpu
                .update_texture(host.device, host.queue, *id, delta);
        }
    }
    if let Some(sdf) = host
        .egui_wgpu
        .callback_resources
        .get::<SdfRenderResources>()
    {
        sdf.sync_from_layout(host.queue, scene.root, scene.theme);
    }
    encode_and_submit_egui(host, scene, &tris, ppp);
    for id in &output.textures_delta.free {
        host.egui_wgpu.free_texture(id);
    }
    output.textures_delta.clear();
}

fn encode_and_submit_egui(
    host: &mut EguiPassHost<'_>,
    scene: &EguiPassScene<'_>,
    tris: &[egui::ClippedPrimitive],
    ppp: f32,
) {
    let screen = ScreenDescriptor {
        size_in_pixels: host.size.into(),
        pixels_per_point: ppp,
    };
    let mut enc = host
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("studio_egui_enc"),
        });
    let extra = host
        .egui_wgpu
        .update_buffers(host.device, host.queue, &mut enc, tris, &screen);
    let pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("studio_egui_pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: scene.view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(theme_clear_color(scene.theme)),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    host.egui_wgpu
        .render(&mut pass.forget_lifetime(), tris, &screen);
    host.queue
        .submit(extra.into_iter().chain(std::iter::once(enc.finish())));
}

/// Frame sizing and timing parameters for [`ingest_studio_events`].
pub struct FrameIngestCfg<'a> {
    pub dims: &'a vstrem_tokens::M3eDimensions,
    pub size: (u32, u32),
    pub dt_s: f32,
}

/// Feeds a batch of [`crate::studio_input::StudioInputEvent`]s into `actor` and builds `RawInput`.
///
/// # Errors
///
/// Returns an error string if pre-solving the layout fails.
pub fn ingest_studio_events(
    input: &mut crate::studio_input::StudioInputController,
    actor: &mut HeadlessActor,
    events: &[crate::studio_input::StudioInputEvent],
    cfg: &FrameIngestCfg<'_>,
) -> Result<RawInput, String> {
    let elapsed_ms =
        vstrem_tokens::f32_to_u32_round_clamped(cfg.dt_s.clamp(0.0, 1.0) * 1000.0, 1000);
    drop(input.advance_time(actor.store_mut(), elapsed_ms));
    let mut raw = build_base_raw_input(cfg.size);
    let pre_root = build_actor_tree(actor);
    let pre_solved = vstrem_ui_layout::solve_layout(&pre_root, cfg.dims, cfg.size.0, cfg.size.1)
        .map_err(|_| "pre-solve layout failed".to_owned())?;
    for &ev in events {
        let mut ctx = crate::studio_input::InputStepCtx {
            store: actor.store_mut(),
            solved: &pre_solved,
            raw: &mut raw,
        };
        drop(input.feed_event(&mut ctx, ev));
    }
    Ok(raw)
}

fn build_actor_tree(actor: &HeadlessActor) -> LayoutNode {
    let (_, metrics) = actor.telemetry();
    let store = actor.store();
    let fps_u32 = vstrem_tokens::f32_to_u32_round_clamped(metrics.fps, u32::from(u16::MAX));
    let props = vstrem_ui_layout::templates::StudioViewProps::from_app_state(
        store.live(),
        store.staged(),
        store.shell(),
        store.staged_diff_count(),
    )
    .with_fps(u16::try_from(fps_u32).unwrap_or(u16::MAX));
    build_live_studio_tree(actor, &props)
}

/// Captured layout, theme, and `egui` tessellation output from one Studio UI pass.
pub struct UiPassOutput {
    pub root: LayoutNode,
    pub solved: vstrem_ui_layout::SolvedLayout,
    pub theme: ResolvedTheme,
    pub output: FullOutput,
}

/// Solves layout, resolves theme, paints the 14-screen Studio UI, and dispatches captured events.
///
/// # Errors
///
/// Returns an error string if `taffy` layout solving fails.
pub fn run_ui_paint_pass(
    egui_ctx: &Context,
    raw: RawInput,
    actor: &mut HeadlessActor,
    ctx: &UiPaintCtx<'_>,
) -> Result<UiPassOutput, String> {
    let root = build_actor_tree(actor);
    let solved = vstrem_ui_layout::solve_layout(&root, ctx.dims, ctx.size.0, ctx.size.1)
        .map_err(|_| "solve layout failed".to_owned())?;
    let shell = *actor.store().shell();
    let theme = ResolvedTheme::resolve(shell.theme_mode, ctx.palettes, ctx.dims);
    let styled = vstrem_ui_theme::StyledTree::from_layout(&root, theme.clone(), ctx.dims);
    let frame = vstrem_adapters::ui_painter::PaintFrame {
        root: &root,
        solved: &solved,
        styled: &styled,
        localizer: ctx.localizer,
        viewport_textures: ctx.textures,
        switch_progress: None,
    };
    let mut captured = Vec::new();
    let output = egui_ctx.run_ui(raw, |ui| {
        captured = vstrem_adapters::ui_painter::paint_styled_region(ui, Pos2::ZERO, &frame);
    });
    if !captured.is_empty() {
        let effects = crate::studio_events::dispatch_studio_ui_events(actor.store_mut(), &captured);
        for effect in effects {
            if let vstrem_domain::AppEffect::LoadVrmFromDisk(path) = effect {
                actor.async_vrm.spawn_load(path);
            }
        }
    }
    Ok(UiPassOutput {
        root,
        solved,
        theme,
        output,
    })
}

/// Borrowed style/token context for [`run_ui_paint_pass`].
pub struct UiPaintCtx<'a> {
    pub palettes: &'a vstrem_tokens::PaletteTokens,
    pub dims: &'a vstrem_tokens::M3eDimensions,
    pub localizer: &'a vstrem_adapters::ui_painter::FluentLocalizer,
    pub textures: vstrem_adapters::ui_painter::ViewportTextures,
    pub size: (u32, u32),
}

fn build_base_raw_input(size: (u32, u32)) -> RawInput {
    let w = f32::from(u16::try_from(size.0).unwrap_or(1600));
    let h = f32::from(u16::try_from(size.1).unwrap_or(1000));
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
        ..RawInput::default()
    }
}

#[cfg(test)]
mod tests {
    use super::build_base_raw_input;

    #[test]
    fn base_raw_input_sets_logical_screen_rect() {
        let raw = build_base_raw_input((1600, 1000));
        let rect = raw.screen_rect.unwrap_or(egui::Rect::ZERO);
        assert!((rect.width() - 1600.0).abs() < 1e-3);
        assert!((rect.height() - 1000.0).abs() < 1e-3);
    }
}
