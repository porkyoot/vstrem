//! 3-pane Storybook `egui` view (5 chapters, live interactive stage + X-Ray, Knobs inspector).

use egui::{Color32, Pos2, RichText, ScrollArea, Ui};
use vstrem_adapters::ui_painter::storybook::xray_overlay::{XRayOverlayInput, paint_xray_overlay};
use vstrem_adapters::ui_painter::{
    PaintFrame, UiLocale, paint_foundations_showcase, paint_styled_region,
};
use vstrem_domain::ThemeMode;
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::storybook::{StoryChapter, StoryPreset, StoryRegistry, audit_layout};
use vstrem_ui_layout::{InteractionState, solve_layout};
use vstrem_ui_theme::{ResolvedTheme, StyledTree, ThemeColor};

use super::session::StorybookSession;

fn c32(color: ThemeColor) -> Color32 {
    let [r, g, b, a] = color.to_srgba8(255);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn f32_to_u32(val: f32) -> u32 {
    vstrem_tokens::f32_to_u32_round_clamped(val.clamp(320.0, 4096.0), 4096)
}

fn apply_solarized_visuals(ctx: &egui::Context, theme: &ResolvedTheme) {
    let mut vis = match theme.mode {
        ThemeMode::SolarizedDark => egui::Visuals::dark(),
        ThemeMode::SolarizedLight => egui::Visuals::light(),
    };
    vis.override_text_color = Some(c32(ThemeColor::from_lab(theme.palette.on_surface_body)));
    vis.panel_fill = c32(theme.surfaces.level1_panel);
    vis.window_fill = c32(theme.surfaces.level1_panel);
    vis.selection.bg_fill = c32(ThemeColor::from_lab(theme.palette.primary_container));
    vis.selection.stroke = egui::Stroke::new(1.0, c32(ThemeColor::from_lab(theme.palette.primary)));
    ctx.set_visuals(vis);
}

fn draw_chapter_sidebar(ui: &mut Ui, session: &mut StorybookSession, theme: &ResolvedTheme) {
    let heading = c32(ThemeColor::from_lab(theme.palette.on_surface));
    let accent = c32(ThemeColor::from_lab(theme.palette.primary));
    ui.heading(RichText::new(session.localizer.get(I18nKey::StorybookTitle)).color(heading));
    ui.separator();
    ScrollArea::vertical().show(ui, |ui| {
        for chapter in StoryChapter::ALL {
            ui.add_space(6.0);
            ui.label(
                RichText::new(session.localizer.get(chapter.label()))
                    .strong()
                    .color(accent),
            );
            for story in StoryRegistry::by_chapter(chapter) {
                let selected = session.selected_story_id == story.id;
                if ui
                    .selectable_label(selected, format!("  {}", story.id))
                    .clicked()
                {
                    session.selected_story_id = story.id;
                    session.push_log(format!("story -> {}", story.id));
                }
            }
        }
    });
}

fn draw_state_knobs(ui: &mut Ui, session: &mut StorybookSession) {
    let states = [
        (I18nKey::StorybookStateAuto, None),
        (
            I18nKey::StorybookStateResting,
            Some(InteractionState::Resting),
        ),
        (
            I18nKey::StorybookStateHovered,
            Some(InteractionState::Hovered),
        ),
        (
            I18nKey::StorybookStateVrFocused,
            Some(InteractionState::VrFocused),
        ),
        (
            I18nKey::StorybookStatePressed,
            Some(InteractionState::Pressed),
        ),
        (
            I18nKey::StorybookStateDisabled,
            Some(InteractionState::Disabled),
        ),
    ];
    ui.horizontal_wrapped(|ui| {
        for (label_key, opt) in states {
            let label = session.localizer.get(label_key).to_owned();
            if ui
                .selectable_label(session.playground.forced_state() == opt, &label)
                .clicked()
            {
                session.set_forced_state(opt);
                session.push_log(format!("state -> {}", label_key.ftl_id()));
            }
        }
    });
}

fn draw_knobs_inspector(ui: &mut Ui, session: &mut StorybookSession, theme: &ResolvedTheme) {
    let heading = c32(ThemeColor::from_lab(theme.palette.on_surface));
    let body = c32(ThemeColor::from_lab(theme.palette.on_surface_body));
    ui.heading(
        RichText::new(session.localizer.get(I18nKey::StorybookInspectorKnobs)).color(heading),
    );
    ui.separator();
    for preset in StoryPreset::ALL {
        let label = session.localizer.get(preset.label()).to_owned();
        if ui
            .selectable_label(session.preset == preset, label)
            .clicked()
        {
            session.set_preset(preset);
        }
    }
    ui.separator();
    ui.label(RichText::new(session.localizer.get(I18nKey::StorybookForceState)).color(body));
    draw_state_knobs(ui, session);
    ui.separator();
    let xray_lbl = session
        .localizer
        .get(I18nKey::StorybookXrayToggle)
        .to_owned();
    ui.checkbox(&mut session.xray_enabled, xray_lbl);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(session.localizer.get(I18nKey::ShellThemeToggle))
            .clicked()
        {
            session.theme_mode = session.theme_mode.toggle();
        }
        if ui
            .button(session.localizer.get(I18nKey::StorybookLocaleToggle))
            .clicked()
        {
            session.set_locale(match session.locale {
                UiLocale::FrFr => UiLocale::EnUs,
                UiLocale::EnUs => UiLocale::FrFr,
            });
        }
    });
    ui.separator();
    ui.label(RichText::new(session.localizer.get(I18nKey::StorybookEventLog)).color(heading));
    ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
        for entry in session.event_log.iter().rev() {
            ui.monospace(RichText::new(entry).color(body));
        }
    });
}

fn draw_stage_panel(ui: &mut Ui, session: &mut StorybookSession, theme: &ResolvedTheme) {
    let story = session.current_story();
    let root = session.build_active_layout();
    let mut styled = StyledTree::from_layout(&root, theme.clone(), &session.dims);
    for (&id, spring) in &session.playground.morph_springs {
        styled.apply_press_morph(id, spring.value(), &session.dims);
    }
    if story.chapter == StoryChapter::FoundationsTokens {
        paint_foundations_showcase(ui, &styled);
        ui.add_space(16.0);
    }
    let avail = ui.available_rect_before_wrap();
    let Ok(solved) = solve_layout(
        &root,
        &session.dims,
        f32_to_u32(avail.width()),
        f32_to_u32(avail.height()),
    ) else {
        return;
    };
    let switch_map = super::session::switch_progress_map(&session.playground);
    let origin = Pos2::new(avail.min.x, avail.min.y + 20.0);
    let frame = PaintFrame {
        root: &root,
        solved: &solved,
        styled: &styled,
        localizer: &session.localizer,
        viewport_textures: vstrem_adapters::ui_painter::ViewportTextures::default(),
        switch_progress: Some(&switch_map),
    };
    let events = paint_styled_region(ui, origin, &frame);
    super::session_events::dispatch_storybook_events(session, &events);
    if session.xray_enabled {
        let report = audit_layout(&solved, &session.dims);
        let xray = XRayOverlayInput {
            origin,
            solved: &solved,
            report: &report,
            styled: &styled,
        };
        paint_xray_overlay(ui.painter(), &xray);
    }
}

/// Renders the full 3-pane Storybook UI (chapters sidebar, live stage + X-Ray, Knobs inspector, telemetry bar).
pub fn draw_storybook_ui(ui: &mut Ui, session: &mut StorybookSession) {
    let theme = ResolvedTheme::resolve(session.theme_mode, &session.palettes, &session.dims);
    apply_solarized_visuals(ui.ctx(), &theme);
    let rail_bg = c32(theme.surfaces.level1_panel);
    let canvas_bg = c32(theme.surfaces.level0_canvas);

    if !session.app_sandbox {
        egui::Panel::bottom("storybook_telemetry_bar")
            .exact_size(34.0)
            .frame(egui::Frame::NONE.fill(rail_bg).inner_margin(6.0))
            .show(ui, |ui| {
                super::telemetry_bar::draw_telemetry_bar(ui, session, &theme);
            });

        egui::Panel::left("storybook_chapters")
            .exact_size(210.0)
            .frame(egui::Frame::NONE.fill(rail_bg).inner_margin(10.0))
            .show(ui, |ui| draw_chapter_sidebar(ui, session, &theme));

        egui::Panel::right("storybook_knobs")
            .exact_size(250.0)
            .frame(egui::Frame::NONE.fill(rail_bg).inner_margin(10.0))
            .show(ui, |ui| draw_knobs_inspector(ui, session, &theme));
    }

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(canvas_bg).inner_margin(16.0))
        .show(ui, |ui| draw_stage_panel(ui, session, &theme));
}

#[cfg(test)]
mod tests {
    use egui::Context;
    use vstrem_adapters::ui_painter::UiLocale;
    use vstrem_domain::ThemeMode;

    use super::{StorybookSession, draw_storybook_ui};

    #[test]
    fn draws_full_three_pane_storybook_ui_headlessly() -> Result<(), String> {
        let mut session =
            StorybookSession::new(ThemeMode::SolarizedDark, UiLocale::FrFr, true, None)?;
        let ctx = Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_storybook_ui(ui, &mut session);
        });
        assert_ne!(output.shapes.len(), 0);
        output.textures_delta.clear();
        Ok(())
    }
}
