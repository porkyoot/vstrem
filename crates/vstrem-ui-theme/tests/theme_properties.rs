//! Property-based and WCAG 2.2 AA contrast tests for `vstrem-ui-theme`.

use proptest::prelude::*;
use vstrem_domain::ThemeMode;
use vstrem_i18n::I18nKey;
use vstrem_tokens::{
    M3eDimensions, PaletteTokens, WCAG_AA_TEXT_MIN, WCAG_AA_UI_MIN, contrast_ratio,
};
use vstrem_ui_layout::{
    DecoratorButtonVariant, InteractionState, KittyCompatibleTuiLogTerminal, LayoutNode,
    TuiLogFilterLevel, WidgetId,
};
use vstrem_ui_theme::{
    ResolvedTheme, StyledTree, evaluate_spring_progress, resolve_button_style,
    resolve_corner_radius,
};

#[test]
fn resolved_dark_and_light_themes_satisfy_wcag_aa_pairs() -> Result<(), vstrem_tokens::TokenError> {
    let palettes = PaletteTokens::embedded()?;
    let dims = M3eDimensions::embedded()?;

    for mode in [ThemeMode::SolarizedDark, ThemeMode::SolarizedLight] {
        let theme = ResolvedTheme::resolve(mode, &palettes, &dims);
        let text_contrast =
            contrast_ratio(theme.surfaces.level0_canvas.lab, theme.palette.on_surface);
        assert!(
            text_contrast >= WCAG_AA_TEXT_MIN,
            "{mode:?} canvas contrast {text_contrast} < {WCAG_AA_TEXT_MIN}"
        );

        let focus_contrast = contrast_ratio(theme.surfaces.level1_panel.lab, theme.palette.primary);
        assert!(
            focus_contrast >= WCAG_AA_UI_MIN,
            "{mode:?} focus halo contrast {focus_contrast} < {WCAG_AA_UI_MIN}"
        );
    }
    let tui = LayoutNode::KittyCompatibleTuiLogTerminal(KittyCompatibleTuiLogTerminal {
        id: WidgetId(9),
        label: I18nKey::NavSystem,
        search_query: String::new(),
        filter_level: TuiLogFilterLevel::All,
        header_lines: Vec::new(),
        entries: Vec::new(),
        state: InteractionState::Resting,
    });
    let theme = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &palettes, &dims);
    let styled = StyledTree::from_layout(&tui, theme, &dims);
    let tui_style = styled.styles.get(&WidgetId(9));
    assert!(tui_style.is_some_and(|s| s.border.is_some() && s.corner_radius_px > 0.0));
    Ok(())
}

proptest! {
    #[test]
    fn corner_morphing_and_spring_progress_stay_bounded(
        t in 0.0_f32..=1.0_f32,
        variant_idx in 0_usize..4,
    ) {
        let palettes = PaletteTokens::embedded().map_err(|e| TestCaseError::fail(e.to_string()))?;
        let dims = M3eDimensions::embedded().map_err(|e| TestCaseError::fail(e.to_string()))?;

        let r = resolve_corner_radius(&dims, InteractionState::Pressed, t);
        prop_assert!(r.is_finite());
        prop_assert!(r >= dims.radii.corner_pressed_morph - 1e-4);
        prop_assert!(r <= dims.radii.corner_pill + 1e-4);

        let fast = evaluate_spring_progress(dims.springs.spatial_spring_fast, t);
        let crit = evaluate_spring_progress(dims.springs.effects_spring_critically_damped, t);
        prop_assert!(fast.is_finite() && (0.0..=1.2).contains(&fast));
        prop_assert!(crit.is_finite() && (0.0..=1.0).contains(&crit));

        let variants = [
            DecoratorButtonVariant::PrimaryFilled,
            DecoratorButtonVariant::SecondaryTonal,
            DecoratorButtonVariant::TertiaryExpressive,
            DecoratorButtonVariant::Outlined,
        ];
        let style = resolve_button_style(&palettes.solarized_dark, &dims, variants[variant_idx], InteractionState::Resting);
        prop_assert!((style.opacity - 1.0).abs() < f32::EPSILON);
    }
}

#[test]
fn button_state_colors_preserve_variant_identity_and_hover_shift()
-> Result<(), vstrem_tokens::TokenError> {
    let p = PaletteTokens::embedded()?;
    let d = M3eDimensions::embedded()?;
    // Outlined: Resting vs Hovered vs VrFocused
    let out_rest = resolve_button_style(
        &p.solarized_dark,
        &d,
        DecoratorButtonVariant::Outlined,
        InteractionState::Resting,
    );
    let out_hov = resolve_button_style(
        &p.solarized_dark,
        &d,
        DecoratorButtonVariant::Outlined,
        InteractionState::Hovered,
    );
    assert!((out_rest.background.lab.l() - p.solarized_dark.surface_container.l()).abs() < 1e-4);
    assert!(
        (out_hov.background.lab.l() - p.solarized_dark.surface_container_highest.l()).abs() < 1e-4
    );
    // PrimaryFilled in Dark (L* > 50 -> shifts -5.0 on Hovered, unchanged on VrFocused)
    let pri_dark_rest = resolve_button_style(
        &p.solarized_dark,
        &d,
        DecoratorButtonVariant::PrimaryFilled,
        InteractionState::Resting,
    );
    let pri_dark_hov = resolve_button_style(
        &p.solarized_dark,
        &d,
        DecoratorButtonVariant::PrimaryFilled,
        InteractionState::Hovered,
    );
    let pri_dark_vr = resolve_button_style(
        &p.solarized_dark,
        &d,
        DecoratorButtonVariant::PrimaryFilled,
        InteractionState::VrFocused,
    );
    assert!((pri_dark_vr.background.lab.l() - pri_dark_rest.background.lab.l()).abs() < 1e-4);
    assert!(
        (pri_dark_hov.background.lab.l() - (pri_dark_rest.background.lab.l() - 5.0)).abs() < 1e-4
    );
    // PrimaryFilled in Light (L* < 50 -> shifts +5.0 on Hovered)
    let pri_light_rest = resolve_button_style(
        &p.solarized_light,
        &d,
        DecoratorButtonVariant::PrimaryFilled,
        InteractionState::Resting,
    );
    let pri_light_hov = resolve_button_style(
        &p.solarized_light,
        &d,
        DecoratorButtonVariant::PrimaryFilled,
        InteractionState::Hovered,
    );
    assert!(
        (pri_light_hov.background.lab.l() - (pri_light_rest.background.lab.l() + 5.0)).abs() < 1e-4
    );
    // Boundary L* == 50.0 shifts -5.0 (strict < 50.0)
    let mut mid_pal = p.solarized_dark;
    mid_pal.primary = vstrem_tokens::LabColor::new(50.0, 0.0, 0.0)?;
    let pri_mid_hov = resolve_button_style(
        &mid_pal,
        &d,
        DecoratorButtonVariant::PrimaryFilled,
        InteractionState::Hovered,
    );
    assert!((pri_mid_hov.background.lab.l() - 45.0).abs() < 1e-4);
    Ok(())
}
