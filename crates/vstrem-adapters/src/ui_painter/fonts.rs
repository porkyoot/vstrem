//! `Recursive` variable font configuration for `egui` (`ui_casual` & `telemetry_mono`).

use std::path::Path;
use std::sync::Arc;

use egui::{Context, FontData, FontDefinitions, FontFamily};
use vstrem_tokens::RecursiveAxisProfile;

/// Logical font family names registered into `egui::Context`.
pub const FONT_UI_CASUAL: &str = "RecursiveUiCasual";
/// Monospace telemetry & Kitty TUI font family name.
pub const FONT_TELEMETRY_MONO: &str = "RecursiveTelemetryMono";

const PROPORTIONAL_FALLBACKS: &[&str] = &[
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
];

const MONO_FALLBACKS: &[&str] = &[
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaMono-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
];

fn load_first_existing(paths: &[&str]) -> Option<Vec<u8>> {
    paths
        .iter()
        .find(|p| Path::new(p).is_file())
        .and_then(|p| std::fs::read(p).ok())
}

fn register_font(defs: &mut FontDefinitions, name: &str, family: FontFamily, bytes: Vec<u8>) {
    defs.font_data
        .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
    defs.families
        .entry(family)
        .or_default()
        .insert(0, name.to_owned());
}

/// Configures `egui` font definitions with `Recursive` variable font bytes (or crisp system TTF fallbacks).
pub fn configure_recursive_fonts(
    ctx: &Context,
    recursive_ttf: Option<&[u8]>,
    _ui_casual: RecursiveAxisProfile,
    _telemetry_mono: RecursiveAxisProfile,
) {
    let mut defs = FontDefinitions::default();
    if let Some(bytes) = recursive_ttf {
        register_font(
            &mut defs,
            FONT_UI_CASUAL,
            FontFamily::Proportional,
            bytes.to_vec(),
        );
        register_font(
            &mut defs,
            FONT_TELEMETRY_MONO,
            FontFamily::Monospace,
            bytes.to_vec(),
        );
    } else {
        if let Some(prop) = load_first_existing(PROPORTIONAL_FALLBACKS) {
            register_font(&mut defs, FONT_UI_CASUAL, FontFamily::Proportional, prop);
        }
        if let Some(mono) = load_first_existing(MONO_FALLBACKS) {
            register_font(&mut defs, FONT_TELEMETRY_MONO, FontFamily::Monospace, mono);
        }
    }
    ctx.set_fonts(defs);
}

#[cfg(test)]
mod tests {
    use egui::Context;
    use vstrem_tokens::M3eDimensions;

    use super::configure_recursive_fonts;

    #[test]
    fn configures_default_fonts_when_recursive_bytes_absent()
    -> Result<(), vstrem_tokens::TokenError> {
        let dims = M3eDimensions::embedded()?;
        let ctx = Context::default();
        configure_recursive_fonts(
            &ctx,
            None,
            dims.typography.ui_casual,
            dims.typography.telemetry_mono,
        );
        let families = ctx.fonts(|r| r.families().len());
        assert!(families >= 2);
        Ok(())
    }
}
