//! `Recursive` variable font configuration for `egui` (`ui_casual` & `telemetry_mono`).

use std::sync::Arc;

use egui::{Context, FontData, FontDefinitions, FontFamily};
use vstrem_tokens::RecursiveAxisProfile;

/// Logical font family names registered into `egui::Context`.
pub const FONT_UI_CASUAL: &str = "RecursiveUiCasual";
/// Monospace telemetry & Kitty TUI font family name.
pub const FONT_TELEMETRY_MONO: &str = "RecursiveTelemetryMono";

const EMBEDDED_CASUAL_OTF: &[u8] =
    include_bytes!("../../../../assets/fonts/RecursiveSansCslSt-Regular.otf");
const EMBEDDED_MONO_OTF: &[u8] =
    include_bytes!("../../../../assets/fonts/RecursiveMonoCslSt-Regular.otf");

fn register_font(defs: &mut FontDefinitions, name: &str, family: FontFamily, bytes: Vec<u8>) {
    defs.font_data
        .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
    defs.families
        .entry(family)
        .or_default()
        .insert(0, name.to_owned());
}

/// Configures `egui` font definitions with `Recursive` variable font bytes (or embedded static `Casual`/`Mono` OTFs).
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
        register_font(
            &mut defs,
            FONT_UI_CASUAL,
            FontFamily::Proportional,
            EMBEDDED_CASUAL_OTF.to_vec(),
        );
        register_font(
            &mut defs,
            FONT_TELEMETRY_MONO,
            FontFamily::Monospace,
            EMBEDDED_MONO_OTF.to_vec(),
        );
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
