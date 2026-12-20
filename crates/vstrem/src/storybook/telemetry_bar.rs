//! Compact `Recursive Mono` telemetry & quick-toggle status bar for interactive `vstrem storybook`.

use egui::{Color32, RichText, Ui};
use vstrem_adapters::ui_painter::UiLocale;
use vstrem_domain::ThemeMode;
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::InteractionState;
use vstrem_ui_layout::storybook::{InteractionMode, PlaygroundEvent, reduce_storybook};
use vstrem_ui_theme::{ResolvedTheme, ThemeColor};

use super::session::StorybookSession;

fn c32(color: ThemeColor) -> Color32 {
    let [r, g, b, a] = color.to_srgba8(255);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

const fn theme_tag(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::SolarizedDark => "Dark",
        ThemeMode::SolarizedLight => "Light",
    }
}

const fn locale_tag(locale: UiLocale) -> &'static str {
    match locale {
        UiLocale::FrFr => "fr-FR",
        UiLocale::EnUs => "en-US",
    }
}

fn draw_mode_and_wave_toggles(ui: &mut Ui, session: &mut StorybookSession, accent: Color32) {
    let mode_key = match session.playground.mode {
        InteractionMode::LiveInteractive => I18nKey::StorybookModeInteractive,
        InteractionMode::ForcedState(_) => I18nKey::StorybookModeForced,
    };
    if ui
        .button(RichText::new(session.localizer.get(mode_key)).color(accent))
        .clicked()
    {
        let next_forced = match session.playground.mode {
            InteractionMode::LiveInteractive => Some(InteractionState::Resting),
            InteractionMode::ForcedState(_) => None,
        };
        session.set_forced_state(next_forced);
    }
    let wave_state = if session.playground.live_wave_enabled {
        "ON"
    } else {
        "OFF"
    };
    let wave_label = format!(
        "{}: {wave_state}",
        session.localizer.get(I18nKey::StorybookLiveWaveToggle),
    );
    if ui.button(RichText::new(wave_label).monospace()).clicked() {
        session.playground =
            reduce_storybook(&session.playground, PlaygroundEvent::ToggleLiveWave, 0.0);
    }
}

fn draw_display_toggles(ui: &mut Ui, session: &mut StorybookSession) {
    let xray_label = format!("X-Ray: {}", if session.xray_enabled { "ON" } else { "OFF" });
    if ui.button(RichText::new(xray_label).monospace()).clicked() {
        session.xray_enabled = !session.xray_enabled;
    }
    if ui
        .button(RichText::new(theme_tag(session.theme_mode)).monospace())
        .clicked()
    {
        session.theme_mode = session.theme_mode.toggle();
        session.playground.set_theme_mode(session.theme_mode);
    }
    if ui
        .button(RichText::new(locale_tag(session.locale)).monospace())
        .clicked()
    {
        session.set_locale(match session.locale {
            UiLocale::FrFr => UiLocale::EnUs,
            UiLocale::EnUs => UiLocale::FrFr,
        });
    }
}

/// Renders the bottom Storybook telemetry readout and quick mode/wave/X-Ray/theme/locale toggles.
pub fn draw_telemetry_bar(ui: &mut Ui, session: &mut StorybookSession, theme: &ResolvedTheme) {
    let ink = c32(ThemeColor::from_lab(theme.palette.on_surface));
    let accent = c32(ThemeColor::from_lab(theme.palette.primary));
    let summary = format!(
        "Last Event: {} | Spring active: {} | Theme: {} | Lang: {}",
        session.playground.last_event_summary,
        session.playground.active_spring_count(),
        theme_tag(session.theme_mode),
        locale_tag(session.locale),
    );
    ui.horizontal_wrapped(|ui| {
        ui.monospace(RichText::new(summary).color(ink));
        ui.separator();
        draw_mode_and_wave_toggles(ui, session, accent);
        draw_display_toggles(ui, session);
    });
}

#[cfg(test)]
mod tests {
    use egui::Context;
    use vstrem_adapters::ui_painter::UiLocale;
    use vstrem_domain::ThemeMode;
    use vstrem_ui_theme::ResolvedTheme;

    use super::{draw_telemetry_bar, locale_tag, theme_tag};
    use crate::storybook::session::StorybookSession;

    #[test]
    fn renders_telemetry_bar_and_formats_tags() -> Result<(), String> {
        assert_eq!(theme_tag(ThemeMode::SolarizedDark), "Dark");
        assert_eq!(theme_tag(ThemeMode::SolarizedLight), "Light");
        assert_eq!(locale_tag(UiLocale::FrFr), "fr-FR");
        assert_eq!(locale_tag(UiLocale::EnUs), "en-US");
        let mut session =
            StorybookSession::new(ThemeMode::SolarizedDark, UiLocale::FrFr, false, None)?;
        let theme = ResolvedTheme::resolve(session.theme_mode, &session.palettes, &session.dims);
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_telemetry_bar(ui, &mut session, &theme);
        });
        assert_ne!(out.shapes.len(), 0);
        out.textures_delta.clear();
        Ok(())
    }
}
