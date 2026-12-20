//! Headless full-canvas `1600x1000` PNG & landmarks JSON exporter (`--export-png`).

use std::path::PathBuf;

use egui::{Color32, Context, Pos2};
use vstrem_adapters::ui_painter::storybook::xray_overlay::{XRayOverlayInput, paint_xray_overlay};
use vstrem_adapters::ui_painter::{
    FluentLocalizer, HeadlessUiRenderer, PaintFrame, SnapshotConfig, configure_recursive_fonts,
    paint_styled_region,
};
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::storybook::{
    StoryDescriptor, StoryFixtureState, StoryPreset, StoryRegistry, StrictAuditConfig,
    StrictAuditInput, audit_layout, audit_layout_strict,
};
use vstrem_ui_layout::{LayoutNode, SolvedLayout, solve_layout};
use vstrem_ui_theme::{ResolvedTheme, StyledTree, ThemeColor};

use super::landmarks::{LandmarksInput, ViewportSize, serialize_landmarks_json};
use crate::storybook_args::StorybookArgs;
use crate::storybook_slugs::{output_slug_for_story, parse_canvas_size, resolve_story_id};

fn c32(color: ThemeColor) -> Color32 {
    let [r, g, b, a] = color.to_srgba8(255);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn select_stories(target: &str) -> Result<Vec<&'static StoryDescriptor>, String> {
    if target.eq_ignore_ascii_case("all") {
        return Ok(StoryRegistry::all().iter().collect());
    }
    let resolved = resolve_story_id(target);
    if let Some(exact) = StoryRegistry::find(resolved) {
        return Ok(vec![exact]);
    }
    let filtered = StoryRegistry::filter(Some(resolved));
    if filtered.is_empty() {
        return Err(format!("no story matched --export-png '{target}'"));
    }
    Ok(filtered)
}

struct ExportEnv {
    dims: M3eDimensions,
    fixture: StoryFixtureState,
    theme: ResolvedTheme,
    localizer: FluentLocalizer,
    viewport: ViewportSize,
    out_dir: PathBuf,
    ctx: Context,
    xray: bool,
    dump_landmarks: bool,
}

fn write_landmarks_json(
    story_id: &str,
    root: &LayoutNode,
    solved: &SolvedLayout,
    env: &ExportEnv,
) -> Result<(), String> {
    let audit_cfg = StrictAuditConfig {
        window_width: f32::from(u16::try_from(env.viewport.width).unwrap_or(u16::MAX)),
        window_height: f32::from(u16::try_from(env.viewport.height).unwrap_or(u16::MAX)),
    };
    let report = audit_layout_strict(
        &StrictAuditInput {
            root,
            solved,
            dims: &env.dims,
            config: audit_cfg,
        },
        &|k| env.localizer.get(k).to_owned(),
    );
    let json = serialize_landmarks_json(
        &LandmarksInput {
            story_id,
            viewport: env.viewport,
            root,
            solved,
        },
        report,
    )?;
    let slug = output_slug_for_story(story_id);
    let json_path = env.out_dir.join(format!("{slug}.landmarks.json"));
    std::fs::write(&json_path, json).map_err(|e| format!("write {}: {e}", json_path.display()))
}

fn export_single_story(
    story: &StoryDescriptor,
    env: &ExportEnv,
    renderer: &mut HeadlessUiRenderer,
) -> Result<PathBuf, String> {
    let root = story.build(&env.fixture, None);
    let solved = solve_layout(&root, &env.dims, env.viewport.width, env.viewport.height)
        .map_err(|e| format!("solve {}: {e}", story.id))?;
    let styled = StyledTree::from_layout(&root, env.theme.clone(), &env.dims);
    renderer.sync_sdf_layout(&root, &env.theme);

    let level0 = env.theme.surfaces.level0_canvas;
    let bg = level0.to_linear_rgba(1.0);
    let cfg = SnapshotConfig {
        width: env.viewport.width,
        height: env.viewport.height,
        clear_rgba: [f64::from(bg[0]), f64::from(bg[1]), f64::from(bg[2]), 1.0],
    };
    let canvas_bg = c32(level0);
    let slug = output_slug_for_story(story.id);
    let png_path = env.out_dir.join(format!("{slug}.png"));
    renderer.render_png_file(&env.ctx, cfg, &png_path, |ui| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(canvas_bg))
            .show(ui, |ui| {
                let frame = PaintFrame {
                    root: &root,
                    solved: &solved,
                    styled: &styled,
                    localizer: &env.localizer,
                    viewport_textures: vstrem_adapters::ui_painter::ViewportTextures::default(),
                };
                let events = paint_styled_region(ui, Pos2::ZERO, &frame);
                tracing::trace!(count = events.len(), "storybook_export_painted");
                if env.xray {
                    let report = audit_layout(&solved, &env.dims);
                    let xray = XRayOverlayInput {
                        origin: Pos2::ZERO,
                        solved: &solved,
                        report: &report,
                        styled: &styled,
                    };
                    paint_xray_overlay(ui.painter(), &xray);
                }
            });
    })?;
    if env.dump_landmarks {
        write_landmarks_json(story.id, &root, &solved, env)?;
    }
    Ok(png_path)
}

/// Runs headless full-canvas PNG export (and optional `.landmarks.json`) for `--export-png`.
///
/// # Errors
///
/// Returns an error string if the target story, `--size`, `wgpu` renderer, or file write fails.
pub fn run_storybook_export(args: &StorybookArgs) -> Result<Vec<PathBuf>, String> {
    let target = args
        .export
        .export_png
        .as_deref()
        .ok_or_else(|| "missing --export-png value".to_owned())?;
    let stories = select_stories(target)?;
    let (width, height) = parse_canvas_size(&args.export.size)?;
    let out_dir = args
        .export
        .out_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from("target/visual-diff/vstrem"));
    let palettes = PaletteTokens::embedded().map_err(|e| e.to_string())?;
    let dims = M3eDimensions::embedded().map_err(|e| e.to_string())?;
    let fixture = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &palettes, &dims);
    let theme = ResolvedTheme::resolve(args.theme_mode(), &palettes, &dims);
    let localizer = FluentLocalizer::load(args.ui_locale());
    let ctx = Context::default();
    configure_recursive_fonts(
        &ctx,
        None,
        dims.typography.ui_casual,
        dims.typography.telemetry_mono,
    );
    let mut renderer = HeadlessUiRenderer::new()?;
    let env = ExportEnv {
        dims,
        fixture,
        theme,
        localizer,
        viewport: ViewportSize { width, height },
        out_dir,
        ctx,
        xray: args.view.xray,
        dump_landmarks: args.export.dump_landmarks,
    };
    let mut saved = Vec::with_capacity(stories.len());
    for story in stories {
        saved.push(export_single_story(story, &env, &mut renderer)?);
    }
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::select_stories;

    #[test]
    fn selects_by_stitch_slug_all_or_substring() -> Result<(), String> {
        assert_eq!(select_stories("all")?.len(), 25);
        let one = select_stories("vrm_live_studio_desktop_vr")?;
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].id, "pages/screen-01-live-studio");
        assert!(select_stories("nonexistent_slug").is_err());
        Ok(())
    }
}
