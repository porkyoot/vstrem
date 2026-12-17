//! `Recursive` variable font configuration for `egui` (`ui_casual` & `telemetry_mono`).

use std::sync::Arc;

use egui::{Context, FontData, FontDefinitions, FontFamily};
use vstrem_tokens::RecursiveAxisProfile;

/// Logical font family names registered into `egui::Context`.
pub const FONT_UI_CASUAL: &str = "RecursiveUiCasual";
/// Monospace telemetry & Kitty TUI font family name.
pub const FONT_TELEMETRY_MONO: &str = "RecursiveTelemetryMono";

/// Configures `egui` font definitions with `Recursive` variable font bytes when provided.
pub fn configure_recursive_fonts(
    ctx: &Context,
    recursive_ttf: Option<&[u8]>,
    _ui_casual: RecursiveAxisProfile,
    _telemetry_mono: RecursiveAxisProfile,
) {
    let mut defs = FontDefinitions::default();
    if let Some(bytes) = recursive_ttf {
        let data = Arc::new(FontData::from_owned(bytes.to_vec()));
        defs.font_data
            .insert(FONT_UI_CASUAL.to_owned(), data.clone());
        defs.font_data.insert(FONT_TELEMETRY_MONO.to_owned(), data);
        defs.families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, FONT_UI_CASUAL.to_owned());
        defs.families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, FONT_TELEMETRY_MONO.to_owned());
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
