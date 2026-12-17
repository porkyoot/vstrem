//! Property-based and WCAG 2.2 AA contrast tests for `vstrem-ui-theme`.

use proptest::prelude::*;
use vstrem_domain::ThemeMode;
use vstrem_tokens::{
    M3eDimensions, PaletteTokens, WCAG_AA_TEXT_MIN, WCAG_AA_UI_MIN, contrast_ratio,
};
use vstrem_ui_layout::{DecoratorButtonVariant, InteractionState};
use vstrem_ui_theme::{
    ResolvedTheme, evaluate_spring_progress, resolve_button_style, resolve_corner_radius,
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
