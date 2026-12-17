//! Contract tests for `vstrem-tokens` CIELAB `L*a*b*`, WCAG 2.2, and TOML SSOT.

use proptest::prelude::*;
use vstrem_tokens::{
    LabColor, LinearSrgb, M3eDimensions, PaletteTokens, Srgb8, TelemetryTokens, TokenError,
    WCAG_AA_TEXT_MIN, WCAG_AA_UI_MIN, contrast_ratio, delta_e, relative_luminance,
    validate_theme_wcag,
};

#[test]
fn lab_color_rejects_out_of_range_and_non_finite_values() {
    assert_eq!(
        LabColor::new(-0.1, 0.0, 0.0),
        Err(TokenError::LightnessOutOfRange(-0.1))
    );
    assert_eq!(
        LabColor::new(100.1, 0.0, 0.0),
        Err(TokenError::LightnessOutOfRange(100.1))
    );
    assert!(matches!(
        LabColor::new(f32::NAN, 0.0, 0.0),
        Err(TokenError::NonFiniteChannel)
    ));
    assert!(matches!(
        LabColor::new(50.0, f32::INFINITY, 0.0),
        Err(TokenError::NonFiniteChannel)
    ));
    assert!(matches!(
        LabColor::new(50.0, 0.0, f32::NEG_INFINITY),
        Err(TokenError::NonFiniteChannel)
    ));
}

#[test]
fn lab_linear_srgb_and_srgb8_conversions_handle_extremes() -> Result<(), TokenError> {
    let black_lab = LabColor::new(0.0, 0.0, 0.0)?;
    let white_lab = LabColor::new(100.0, 0.0, 0.0)?;

    let black_lin = black_lab.to_linear_srgb();
    let white_lin = white_lab.to_linear_srgb();
    assert!((black_lin.r).abs() < 1e-5);
    assert!((white_lin.r - 1.0).abs() < 1e-4);
    assert_eq!(black_lin.to_srgb8(), Srgb8::new(0, 0, 0));
    assert_eq!(white_lin.to_srgb8(), Srgb8::new(255, 255, 255));
    assert_eq!(black_lab.to_srgb8(), Srgb8::new(0, 0, 0));
    assert_eq!(white_lab.to_srgb8(), Srgb8::new(255, 255, 255));

    let back_black = LabColor::from_srgb8(Srgb8::new(0, 0, 0));
    let back_white = LabColor::from_srgb8(Srgb8::new(255, 255, 255));
    assert!(delta_e(black_lab, back_black) < 1e-3);
    assert!(delta_e(white_lab, back_white) < 1e-2);
    Ok(())
}

#[test]
fn wcag_luminance_and_contrast_ratio_match_spec() -> Result<(), TokenError> {
    let black = LabColor::new(0.0, 0.0, 0.0)?;
    let white = LabColor::new(100.0, 0.0, 0.0)?;
    assert!((relative_luminance(black)).abs() < 1e-5);
    assert!((relative_luminance(white) - 1.0).abs() < 1e-4);

    let max_ratio = contrast_ratio(black, white);
    assert!((max_ratio - 21.0).abs() < 0.05);
    assert!((contrast_ratio(white, black) - max_ratio).abs() < 1e-5);
    assert!((contrast_ratio(black, black) - 1.0).abs() < 1e-5);

    let lin = LinearSrgb::new(0.5, 0.25, 0.125);
    assert!((lin.relative_luminance() - 0.294_125_f32).abs() < 1e-6);
    assert!((WCAG_AA_TEXT_MIN - 4.5).abs() < f32::EPSILON);
    assert!((WCAG_AA_UI_MIN - 3.0).abs() < f32::EPSILON);
    Ok(())
}

#[test]
fn embedded_palette_toml_loads_and_passes_wcag_aa() -> Result<(), TokenError> {
    let palettes = PaletteTokens::embedded()?;
    validate_theme_wcag(&palettes.solarized_dark)?;
    validate_theme_wcag(&palettes.solarized_light)?;

    let dark = palettes.solarized_dark;
    let light = palettes.solarized_light;
    assert!(dark.surface_dim.l() < dark.surface.l());
    assert!(dark.surface.l() < dark.surface_container_lowest.l());
    assert!(dark.surface_container_lowest.l() < dark.surface_container.l());
    assert!(dark.surface_container.l() < dark.surface_container_high.l());
    assert!(dark.surface_container_high.l() < dark.surface_container_highest.l());
    assert!(dark.surface.l() < light.surface.l());
    assert!(dark.on_surface.l() > light.on_surface.l());
    assert_ne!(dark.surface_alpha_checker_a, dark.surface_alpha_checker_b);
    assert_ne!(dark.gizmo_x.to_srgb8(), dark.gizmo_y.to_srgb8());
    assert_ne!(dark.gizmo_y.to_srgb8(), dark.gizmo_z.to_srgb8());
    assert_ne!(dark.primary.to_srgb8(), dark.secondary.to_srgb8());
    assert_ne!(dark.secondary.to_srgb8(), dark.tertiary.to_srgb8());

    let mut broken = dark;
    broken.on_surface = broken.surface;
    assert!(matches!(
        validate_theme_wcag(&broken),
        Err(TokenError::InsufficientContrast { .. })
    ));
    Ok(())
}

#[test]
fn embedded_m3e_dimensions_toml_loads_with_design_md_constraints() -> Result<(), TokenError> {
    let dims = M3eDimensions::embedded()?;
    assert!((dims.spacing.grid_unit - 8.0).abs() < f32::EPSILON);
    assert!((dims.spacing.split_chip_gap - 3.0).abs() < f32::EPSILON);
    assert!((dims.spacing.friend_tight - 8.0).abs() < f32::EPSILON);
    assert!((dims.spacing.friend_group - 16.0).abs() < f32::EPSILON);
    assert!((dims.spacing.section_gap - 24.0).abs() < f32::EPSILON);
    assert!((dims.split_stage.vr_min_hit_target - 56.0).abs() < f32::EPSILON);
    assert!((dims.split_stage.floating_toolbar_height - 64.0).abs() < f32::EPSILON);
    assert!((dims.split_stage.nav_rail_width - 88.0).abs() < f32::EPSILON);
    assert!((dims.split_stage.inspector_width_compact - 320.0).abs() < f32::EPSILON);
    assert!((dims.split_stage.inspector_width_standard - 430.0).abs() < f32::EPSILON);
    assert!((dims.radii.corner_none).abs() < f32::EPSILON);
    assert!((dims.radii.corner_inner_split - 6.0).abs() < f32::EPSILON);
    assert!((dims.radii.corner_pressed_morph - 14.0).abs() < f32::EPSILON);
    assert!((dims.radii.corner_thumbnail - 18.0).abs() < f32::EPSILON);
    assert!((dims.radii.corner_pip - 20.0).abs() < f32::EPSILON);
    assert!((dims.radii.corner_card - 24.0).abs() < f32::EPSILON);
    assert!((dims.radii.corner_pill - 9999.0).abs() < f32::EPSILON);
    assert_eq!(dims.typography.font_family_primary, "Recursive");
    assert!((dims.typography.ui_casual.mono).abs() < f32::EPSILON);
    assert!((dims.typography.ui_casual.casl - 1.0).abs() < f32::EPSILON);
    assert!((dims.typography.telemetry_mono.mono - 1.0).abs() < f32::EPSILON);
    assert!((dims.typography.telemetry_mono.casl - 0.5).abs() < f32::EPSILON);
    assert!((dims.typography.scale.headline_medium.size_px - 24.0).abs() < f32::EPSILON);
    assert!((dims.typography.scale.mono_metric.size_px - 14.0).abs() < f32::EPSILON);
    assert!((dims.springs.spatial_spring_fast.stiffness - 420.0).abs() < f32::EPSILON);
    assert!((dims.springs.spatial_spring_fast.damping_ratio - 0.76).abs() < f32::EPSILON);
    assert!(dims.springs.spatial_spring_fast.allow_overshoot);
    assert!((dims.springs.spatial_spring_default.stiffness - 320.0).abs() < f32::EPSILON);
    assert!((dims.springs.spatial_spring_default.damping_ratio - 0.80).abs() < f32::EPSILON);
    assert!(dims.springs.spatial_spring_default.allow_overshoot);
    assert!((dims.springs.effects_spring_critically_damped.stiffness - 500.0).abs() < f32::EPSILON);
    assert!(
        (dims.springs.effects_spring_critically_damped.damping_ratio - 1.0).abs() < f32::EPSILON
    );
    assert!(
        !dims
            .springs
            .effects_spring_critically_damped
            .allow_overshoot
    );
    assert!((dims.aspect_ratios.ultrawide_21_9.ratio() - (21.0 / 9.0)).abs() < 1e-5);
    assert!((dims.aspect_ratios.widescreen_16_9.ratio() - (16.0 / 9.0)).abs() < 1e-5);
    assert!((dims.aspect_ratios.classic_4_3.ratio() - (4.0 / 3.0)).abs() < 1e-5);
    assert!((dims.aspect_ratios.square_1_1.ratio() - 1.0).abs() < 1e-5);
    assert!((dims.aspect_ratios.vertical_9_16.ratio() - (9.0 / 16.0)).abs() < 1e-5);
    Ok(())
}

#[test]
fn solarized_telemetry_tokens_are_distinct_between_dark_and_light() {
    let dark = TelemetryTokens::solarized_dark();
    let light = TelemetryTokens::solarized_light();

    assert!(dark.background.l() < light.background.l());
    assert!(dark.foreground.l() > light.foreground.l());
    assert_ne!(dark.error.to_srgb8(), dark.info.to_srgb8());
    assert_ne!(dark.warn.to_srgb8(), dark.debug.to_srgb8());
    assert_ne!(dark.trace.to_srgb8(), dark.error.to_srgb8());
}

proptest! {
    #[test]
    fn valid_lab_always_converts_deterministically(
        l in 0.0_f32..=100.0_f32,
        a in -128.0_f32..=127.0_f32,
        b in -128.0_f32..=127.0_f32,
    ) {
        let color = LabColor::new(l, a, b);
        prop_assert!(color.is_ok());
        if let Ok(lab) = color {
            let lin = lab.to_linear_srgb();
            prop_assert!((0.0..=1.0).contains(&lin.r));
            prop_assert!((0.0..=1.0).contains(&lin.g));
            prop_assert!((0.0..=1.0).contains(&lin.b));
            prop_assert_eq!(lab.to_srgb8(), lab.to_srgb8());
        }
    }

    #[test]
    fn srgb8_round_trips_through_cielab(r in 0u8..=255u8, g in 0u8..=255u8, b in 0u8..=255u8) {
        let original = Srgb8::new(r, g, b);
        let lab = LabColor::from_srgb8(original);
        let round_trip = lab.to_srgb8();
        prop_assert!(original.r.abs_diff(round_trip.r) <= 1);
        prop_assert!(original.g.abs_diff(round_trip.g) <= 1);
        prop_assert!(original.b.abs_diff(round_trip.b) <= 1);
    }

    #[test]
    fn contrast_ratio_is_symmetric_and_bounded(
        l1 in 0.0_f32..=100.0_f32,
        l2 in 0.0_f32..=100.0_f32,
    ) {
        if let (Ok(c1), Ok(c2)) = (LabColor::new(l1, 0.0, 0.0), LabColor::new(l2, 0.0, 0.0)) {
            let r12 = contrast_ratio(c1, c2);
            let r21 = contrast_ratio(c2, c1);
            prop_assert!((1.0..=21.05).contains(&r12));
            prop_assert!((r12 - r21).abs() < 1e-5);
        }
    }
}
