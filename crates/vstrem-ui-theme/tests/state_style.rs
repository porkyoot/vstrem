//! Unit tests for `state_style` morphing, focus halo, font axes, and spring evaluation.

use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::{DecoratorButtonVariant, InteractionState, SurfaceRole};
use vstrem_ui_theme::{
    FontRole, evaluate_spring_progress, resolve_button_style, resolve_corner_radius,
    resolve_font_axis, resolve_surface_style,
};

#[test]
fn button_and_surface_styles_resolve_morphing_and_halo() -> Result<(), vstrem_tokens::TokenError> {
    let p = PaletteTokens::embedded()?;
    let dims = M3eDimensions::embedded()?;
    let focused = resolve_button_style(
        &p.solarized_dark,
        &dims,
        DecoratorButtonVariant::PrimaryFilled,
        InteractionState::VrFocused,
    );
    assert!(focused.focus_halo.is_some());
    let pressed = resolve_button_style(
        &p.solarized_dark,
        &dims,
        DecoratorButtonVariant::SecondaryTonal,
        InteractionState::Pressed,
    );
    assert!((pressed.corner_radius_px - dims.radii.corner_pressed_morph).abs() < f32::EPSILON);
    let disabled = resolve_button_style(
        &p.solarized_dark,
        &dims,
        DecoratorButtonVariant::Outlined,
        InteractionState::Disabled,
    );
    assert!((disabled.opacity - 0.38).abs() < f32::EPSILON && disabled.border.is_some());
    let rail = resolve_surface_style(&p.solarized_dark, &dims, SurfaceRole::NavRail);
    assert!((rail.corner_radius_px - dims.radii.corner_card).abs() < f32::EPSILON);
    let mid_r = resolve_corner_radius(&dims, InteractionState::Pressed, 0.5);
    assert!(mid_r > dims.radii.corner_pressed_morph && mid_r < dims.radii.corner_pill);
    assert!((resolve_font_axis(&dims, FontRole::TelemetryMono).mono - 1.0).abs() < f32::EPSILON);
    assert!((evaluate_spring_progress(dims.springs.spatial_spring_fast, 0.0)).abs() < f32::EPSILON);
    assert!(
        (evaluate_spring_progress(dims.springs.spatial_spring_fast, 1.0) - 1.0).abs()
            < f32::EPSILON
    );
    Ok(())
}
