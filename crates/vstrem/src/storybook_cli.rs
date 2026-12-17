//! CLI argument parsing, headless `--check-all` verifier, and PNG snapshot exporter for `vstrem storybook`.

use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};
use egui::Context;
use vstrem_adapters::ui_painter::{
    FluentLocalizer, HeadlessUiRenderer, SnapshotConfig, UiLocale, configure_recursive_fonts,
};
use vstrem_core::BroadcastStore;
use vstrem_domain::{AmbianceSubView, StudioRoute, ThemeMode, UnitFloat, WindPhysicsState};
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::storybook::{
    StoryDescriptor, StoryFixtureState, StoryPreset, StoryRegistry, StoryVerificationResult,
    VerifyConfig, verify_story,
};
use vstrem_ui_theme::{ResolvedTheme, StyledTree};

use crate::storybook_session::StorybookSession;
use crate::storybook_ui::draw_storybook_ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum StoryThemeArg {
    /// Solarized Dark (`Base03`).
    Dark,
    /// Solarized Light (`Base3`).
    Light,
}

impl From<StoryThemeArg> for ThemeMode {
    fn from(value: StoryThemeArg) -> Self {
        match value {
            StoryThemeArg::Dark => Self::SolarizedDark,
            StoryThemeArg::Light => Self::SolarizedLight,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum StoryLangArg {
    /// French (`fr-FR`).
    Fr,
    /// English (`en-US`).
    En,
}

impl From<StoryLangArg> for UiLocale {
    fn from(value: StoryLangArg) -> Self {
        match value {
            StoryLangArg::Fr => Self::FrFr,
            StoryLangArg::En => Self::EnUs,
        }
    }
}

/// Arguments for the `vstrem storybook` subcommand.
#[derive(Debug, Clone, Args)]
pub struct StorybookArgs {
    /// Optional substring filter matching story ID or chapter slug.
    #[arg(long)]
    pub filter: Option<String>,
    /// Initial Solarized theme (`dark` or `light`).
    #[arg(long, value_enum, default_value_t = StoryThemeArg::Dark)]
    theme: StoryThemeArg,
    /// Initial Fluent interface language (`fr` or `en`).
    #[arg(long, value_enum, default_value_t = StoryLangArg::Fr)]
    lang: StoryLangArg,
    /// Headless CI mode: verify `taffy` layout, collisions, and `>= 56px` targets across Dark/Light & FR/EN.
    #[arg(long, default_value_t = false)]
    pub check_all: bool,
    /// Enable X-Ray `56px` layout overlay on startup or in exported PNG snapshots.
    #[arg(long, default_value_t = false)]
    pub xray: bool,
    /// Render matching stories headlessly into PNG images inside this directory.
    #[arg(long)]
    pub snapshot_dir: Option<PathBuf>,
}

impl StorybookArgs {
    /// Returns the resolved initial [`ThemeMode`].
    #[must_use]
    pub fn theme_mode(&self) -> ThemeMode {
        self.theme.into()
    }

    /// Returns the resolved initial [`UiLocale`].
    #[must_use]
    pub fn ui_locale(&self) -> UiLocale {
        self.lang.into()
    }
}

struct CheckContext {
    palettes: PaletteTokens,
    dims: M3eDimensions,
    fr: FluentLocalizer,
    en: FluentLocalizer,
}

fn verify_staging_fixture_contract() -> Result<(), String> {
    let mut store = BroadcastStore::new(WindPhysicsState::default());
    store.navigate(StudioRoute::Ambiance(AmbianceSubView::Wind));
    let effects = store.apply_edit(|w| w.speed = UnitFloat::clamped(0.65));
    if !effects.is_empty() || store.staged_diff_count() == 0 {
        return Err("BroadcastStore staging fixture failed to isolate staged diff".to_owned());
    }
    Ok(())
}

fn verify_story_entry(
    story: &StoryDescriptor,
    fixture: &StoryFixtureState,
    ctx: &CheckContext,
) -> Result<usize, String> {
    let res: StoryVerificationResult =
        verify_story(story, fixture, &ctx.dims, VerifyConfig::default())
            .map_err(|e| format!("story {} layout error: {e}", story.id))?;
    if !res.report.is_clean() {
        return Err(format!(
            "story {} ({}) failed X-Ray: {} hit violations, {} collisions",
            story.id,
            fixture.preset.slug(),
            res.report.hit_target_violations.len(),
            res.report.collisions.len(),
        ));
    }
    let root = story.build(fixture, None);
    for mode in [ThemeMode::SolarizedDark, ThemeMode::SolarizedLight] {
        let theme = ResolvedTheme::resolve(mode, &ctx.palettes, &ctx.dims);
        let styled = StyledTree::from_layout(&root, theme, &ctx.dims);
        if styled.styles.is_empty() {
            return Err(format!("story {} produced empty StyledTree", story.id));
        }
    }
    for loc in [&ctx.fr, &ctx.en] {
        if loc.get(story.title).is_empty() {
            return Err(format!(
                "story {} empty title in {:?}",
                story.id,
                loc.locale()
            ));
        }
    }
    Ok(4)
}

/// Runs headless layout, `56px` X-Ray audit, theme, and Fluent i18n checks across all matching stories.
///
/// # Errors
///
/// Returns an error description if no story matches `--filter`, a layout error occurs,
/// or any control has a collision or hit target `< 56px`.
pub fn run_storybook_check_all(args: &StorybookArgs) -> Result<String, String> {
    verify_staging_fixture_contract()?;
    let ctx = CheckContext {
        palettes: PaletteTokens::embedded().map_err(|e| e.to_string())?,
        dims: M3eDimensions::embedded().map_err(|e| e.to_string())?,
        fr: FluentLocalizer::load(UiLocale::FrFr),
        en: FluentLocalizer::load(UiLocale::EnUs),
    };
    let stories = StoryRegistry::filter(args.filter.as_deref());
    if stories.is_empty() {
        return Err(format!("no storybook stories matched {:?}", args.filter));
    }
    let mut total_checks = 0_usize;
    for preset in StoryPreset::ALL {
        let fixture = StoryFixtureState::from_preset(preset, &ctx.palettes, &ctx.dims);
        for story in &stories {
            total_checks += verify_story_entry(story, &fixture, &ctx)?;
        }
    }
    Ok(format!(
        "storybook verify OK: {} stories x 4 presets x Dark/Light x FR/EN ({total_checks} matrix checks, 0 violations)",
        stories.len()
    ))
}

/// Renders all matching Storybook views headlessly into PNG files inside `out_dir`.
///
/// # Errors
///
/// Returns an error string if the headless `wgpu` renderer, layout, or PNG write fails.
pub fn run_storybook_snapshots(
    args: &StorybookArgs,
    out_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    let stories = StoryRegistry::filter(args.filter.as_deref());
    if stories.is_empty() {
        return Err(format!("no storybook stories matched {:?}", args.filter));
    }
    let mut renderer = HeadlessUiRenderer::new()?;
    let mut session = StorybookSession::new(
        args.theme.into(),
        args.lang.into(),
        args.xray,
        args.filter.as_deref(),
    )?;
    let ctx = Context::default();
    configure_recursive_fonts(
        &ctx,
        None,
        session.dims.typography.ui_casual,
        session.dims.typography.telemetry_mono,
    );
    let theme = ResolvedTheme::resolve(session.theme_mode, &session.palettes, &session.dims);
    let bg = theme.surfaces.level0_canvas.to_linear_rgba(1.0);
    let cfg = SnapshotConfig {
        width: 1440,
        height: 900,
        clear_rgba: [f64::from(bg[0]), f64::from(bg[1]), f64::from(bg[2]), 1.0],
    };
    let mut saved = Vec::with_capacity(stories.len());
    for story in stories {
        session.selected_story_id = story.id;
        let root = story.build(&session.fixture, session.forced_state);
        renderer.sync_sdf_layout(&root, &theme);
        let path = out_dir.join(format!("{}.png", story.id.replace('/', "_")));
        renderer.render_png_file(&ctx, cfg, &path, |ui| draw_storybook_ui(ui, &mut session))?;
        saved.push(path);
    }
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::{StoryLangArg, StoryThemeArg, StorybookArgs, run_storybook_check_all};

    #[test]
    fn check_all_passes_for_full_catalog_and_rejects_unknown_filter() -> Result<(), String> {
        let ok_args = StorybookArgs {
            filter: None,
            theme: StoryThemeArg::Dark,
            lang: StoryLangArg::Fr,
            check_all: true,
            xray: false,
            snapshot_dir: None,
        };
        let summary = run_storybook_check_all(&ok_args)?;
        assert!(summary.contains("0 violations"));
        let bad_args = StorybookArgs {
            filter: Some("nonexistent-story".to_owned()),
            ..ok_args
        };
        assert!(run_storybook_check_all(&bad_args).is_err());
        Ok(())
    }
}
