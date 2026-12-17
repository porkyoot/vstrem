//! CLI argument definitions for `vstrem storybook`.

use std::path::PathBuf;

use clap::{Args, ValueEnum};
use vstrem_adapters::ui_painter::UiLocale;
use vstrem_domain::ThemeMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StoryThemeArg {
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
pub enum StoryLangArg {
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

#[derive(Debug, Clone, Copy, Args, Default)]
pub struct StorybookViewOpts {
    /// Enable X-Ray `56px` layout overlay on startup or in exported PNG snapshots.
    #[arg(long, default_value_t = false)]
    pub xray: bool,
}

/// Headless visual-diff PNG & landmarks export options (`--export-png`).
#[derive(Debug, Clone, Args, Default)]
pub struct StorybookExportOpts {
    /// Story ID, Stitch screen slug, or `all` to render headlessly to PNG.
    #[arg(long)]
    pub export_png: Option<String>,
    /// Output directory for `--export-png` (defaults to `target/visual-diff/vstrem`).
    #[arg(long)]
    pub out_dir: Option<PathBuf>,
    /// Target offscreen canvas dimensions `WxH` (e.g. `1600x1000`).
    #[arg(long, default_value = "1600x1000")]
    pub size: String,
    /// Write `<id>.landmarks.json` alongside each PNG with region rects and strict audit violations.
    #[arg(long, default_value_t = false)]
    pub dump_landmarks: bool,
}

/// Arguments for the `vstrem storybook` subcommand.
#[derive(Debug, Clone, Args)]
pub struct StorybookArgs {
    /// Optional substring filter matching story ID or chapter slug.
    #[arg(long)]
    pub filter: Option<String>,
    /// Initial Solarized theme (`dark` or `light`).
    #[arg(long, value_enum, default_value_t = StoryThemeArg::Dark)]
    pub theme: StoryThemeArg,
    /// Initial Fluent interface language (`fr` or `en`).
    #[arg(long, value_enum, default_value_t = StoryLangArg::Fr)]
    pub lang: StoryLangArg,
    /// Headless CI mode: verify `taffy` layout, collisions, and `>= 56px` targets across Dark/Light & FR/EN.
    #[arg(long, default_value_t = false)]
    pub check_all: bool,
    /// Flattened visual overlay options (`--xray`).
    #[command(flatten)]
    pub view: StorybookViewOpts,
    /// Flattened headless PNG & landmarks export options (`--export-png`, `--out-dir`, `--size`, `--dump-landmarks`).
    #[command(flatten)]
    pub export: StorybookExportOpts,
    /// Render matching stories headlessly into PNG images inside this directory.
    #[arg(long)]
    pub snapshot_dir: Option<PathBuf>,
    /// Launch full-screen interactive 6-destination / 14-screen app sandbox on simulated `BroadcastStore`.
    #[arg(long, default_value_t = false)]
    pub app_sandbox: bool,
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

#[cfg(test)]
mod tests {
    use vstrem_adapters::ui_painter::UiLocale;
    use vstrem_domain::ThemeMode;

    use super::{
        StoryLangArg, StoryThemeArg, StorybookArgs, StorybookExportOpts, StorybookViewOpts,
    };

    #[test]
    fn resolves_theme_and_locale_from_args() {
        let args = StorybookArgs {
            filter: None,
            theme: StoryThemeArg::Light,
            lang: StoryLangArg::En,
            check_all: false,
            view: StorybookViewOpts { xray: true },
            export: StorybookExportOpts::default(),
            snapshot_dir: None,
            app_sandbox: true,
        };
        assert_eq!(args.theme_mode(), ThemeMode::SolarizedLight);
        assert_eq!(args.ui_locale(), UiLocale::EnUs);
    }
}
