//! Pure state-to-style, corner-morphing, VR focus halo, and `Recursive` font axis resolution.

use vstrem_tokens::{M3eDimensions, RecursiveAxisProfile, SpringSpec, ThemePalette};
use vstrem_ui_layout::{DecoratorButtonVariant, InteractionState, SurfaceRole};

use super::color::ThemeColor;

/// Logical font axis selection (`Recursive` single variable font).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontRole {
    /// Friendly proportional UI (`MONO=0.0, CASL=1.0`).
    UiCasual,
    /// Tabular telemetry, math & Kitty TUI (`MONO=1.0, CASL=0.5`).
    TelemetryMono,
}

/// `2px` outer focus ring in Solarized Cyan appearing on VR laser-pointer ray entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FocusHalo {
    /// Ring color (Primary Cyan).
    pub color: ThemeColor,
    /// Ring thickness in logical `px` (`2.0`).
    pub width_px: f32,
}

/// Fully resolved visual style for a widget or surface node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedWidgetStyle {
    /// Background fill color.
    pub background: ThemeColor,
    /// Foreground text/icon color.
    pub foreground: ThemeColor,
    /// Optional `1px` or `2px` border color.
    pub border: Option<ThemeColor>,
    /// Optional VR laser focus halo (`2px` Cyan).
    pub focus_halo: Option<FocusHalo>,
    /// Resolved corner radius in `px` (supports `9999px -> 14px` morphing).
    pub corner_radius_px: f32,
    /// Resolved `Recursive` variable font axis profile.
    pub font_axis: RecursiveAxisProfile,
    /// Opacity multiplier in `[0.0, 1.0]`.
    pub opacity: f32,
}

/// Evaluates a damped spring interpolation factor in `[0.0, 1.25]` for shape morphing.
#[must_use]
pub fn evaluate_spring_progress(spring: SpringSpec, normalized_time: f32) -> f32 {
    let t = normalized_time.clamp(0.0, 1.0);
    if t <= 0.0 || t >= 1.0 {
        return t;
    }
    let omega = spring.stiffness.sqrt() * 0.25;
    let raw = (-spring.damping_ratio * omega * t)
        .exp()
        .mul_add(-(omega * t).cos(), 1.0);
    raw.clamp(0.0, if spring.allow_overshoot { 1.2 } else { 1.0 })
}

/// Resolves pill-to-squircle corner radius (`9999px -> 14px`) for interactive buttons.
#[must_use]
pub fn resolve_corner_radius(dims: &M3eDimensions, state: InteractionState, press_t: f32) -> f32 {
    let pill = dims.radii.corner_pill;
    if matches!(state, InteractionState::Pressed) {
        (dims.radii.corner_pressed_morph - pill).mul_add(press_t.clamp(0.0, 1.0), pill)
    } else {
        pill
    }
}

/// Resolves the `Recursive` font axis profile for a [`FontRole`].
#[must_use]
pub const fn resolve_font_axis(dims: &M3eDimensions, role: FontRole) -> RecursiveAxisProfile {
    match role {
        FontRole::UiCasual => dims.typography.ui_casual,
        FontRole::TelemetryMono => dims.typography.telemetry_mono,
    }
}

/// Resolves [`FocusHalo`] for an [`InteractionState`] (`2px` Cyan on `VrFocused`).
#[must_use]
pub fn resolve_focus_halo(palette: &ThemePalette, state: InteractionState) -> Option<FocusHalo> {
    matches!(state, InteractionState::VrFocused).then(|| FocusHalo {
        color: ThemeColor::from_lab(palette.primary),
        width_px: 2.0,
    })
}

struct ButtonColors {
    bg: vstrem_tokens::LabColor,
    fg: vstrem_tokens::LabColor,
    border: Option<vstrem_tokens::LabColor>,
}

const fn button_colors(palette: &ThemePalette, variant: DecoratorButtonVariant) -> ButtonColors {
    match variant {
        DecoratorButtonVariant::PrimaryFilled => ButtonColors {
            bg: palette.primary,
            fg: palette.on_primary,
            border: None,
        },
        DecoratorButtonVariant::SecondaryTonal => ButtonColors {
            bg: palette.secondary_container,
            fg: palette.on_secondary_container,
            border: None,
        },
        DecoratorButtonVariant::TertiaryExpressive => ButtonColors {
            bg: palette.tertiary,
            fg: palette.on_tertiary,
            border: None,
        },
        DecoratorButtonVariant::Outlined => ButtonColors {
            bg: palette.surface_container,
            fg: palette.on_surface,
            border: Some(palette.outline_variant),
        },
    }
}

fn button_state_colors(
    palette: &ThemePalette,
    variant: DecoratorButtonVariant,
    state: InteractionState,
) -> ButtonColors {
    let colors = button_colors(palette, variant);
    if matches!(variant, DecoratorButtonVariant::Outlined)
        && matches!(
            state,
            InteractionState::Hovered | InteractionState::VrFocused
        )
    {
        return ButtonColors {
            bg: palette.surface_container_highest,
            fg: palette.on_surface,
            border: colors.border,
        };
    }
    if !matches!(variant, DecoratorButtonVariant::Outlined) && state == InteractionState::Hovered {
        let delta = if colors.bg.l() < 50.0 { 5.0 } else { -5.0 };
        let l = (colors.bg.l() + delta).clamp(0.0, 100.0);
        let shifted =
            vstrem_tokens::LabColor::new(l, colors.bg.a(), colors.bg.b()).unwrap_or(colors.bg);
        return ButtonColors {
            bg: shifted,
            fg: colors.fg,
            border: colors.border,
        };
    }
    colors
}

/// Resolves a [`DecoratorButtonVariant`] and [`InteractionState`] into a [`ResolvedWidgetStyle`].
#[must_use]
pub fn resolve_button_style(
    palette: &ThemePalette,
    dims: &M3eDimensions,
    variant: DecoratorButtonVariant,
    state: InteractionState,
) -> ResolvedWidgetStyle {
    let colors = button_state_colors(palette, variant, state);
    ResolvedWidgetStyle {
        background: ThemeColor::from_lab(colors.bg),
        foreground: ThemeColor::from_lab(colors.fg),
        border: colors.border.map(ThemeColor::from_lab),
        focus_halo: resolve_focus_halo(palette, state),
        corner_radius_px: resolve_corner_radius(dims, state, 1.0),
        font_axis: resolve_font_axis(dims, FontRole::UiCasual),
        opacity: if state.is_disabled() { 0.38 } else { 1.0 },
    }
}

const fn surface_colors(palette: &ThemePalette, role: SurfaceRole) -> ButtonColors {
    let (bg, border) = match role {
        SurfaceRole::Canvas => (palette.surface, None),
        SurfaceRole::NavRail => (palette.surface_container, None),
        SurfaceRole::InspectorCard => (
            palette.surface_container_high,
            Some(palette.outline_variant),
        ),
        SurfaceRole::FloatingToolbar => (palette.surface_container_highest, None),
        SurfaceRole::LivePip => (palette.surface_container, Some(palette.tertiary)),
    };
    ButtonColors {
        bg,
        fg: palette.on_surface,
        border,
    }
}

/// Resolves a [`SurfaceRole`] into a [`ResolvedWidgetStyle`] using tonal elevation.
#[must_use]
pub fn resolve_surface_style(
    palette: &ThemePalette,
    dims: &M3eDimensions,
    role: SurfaceRole,
) -> ResolvedWidgetStyle {
    let spec = surface_colors(palette, role);
    let corner_radius_px = match role {
        SurfaceRole::Canvas => dims.radii.corner_none,
        SurfaceRole::NavRail | SurfaceRole::InspectorCard => dims.radii.corner_card,
        SurfaceRole::FloatingToolbar => dims.radii.corner_pill,
        SurfaceRole::LivePip => dims.radii.corner_pip,
    };
    ResolvedWidgetStyle {
        background: ThemeColor::from_lab(spec.bg),
        foreground: ThemeColor::from_lab(spec.fg),
        border: spec.border.map(ThemeColor::from_lab),
        focus_halo: None,
        corner_radius_px,
        font_axis: resolve_font_axis(dims, FontRole::UiCasual),
        opacity: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};
    use vstrem_ui_layout::{DecoratorButtonVariant, InteractionState, SurfaceRole};

    use super::{
        FontRole, evaluate_spring_progress, resolve_button_style, resolve_corner_radius,
        resolve_font_axis, resolve_surface_style,
    };

    #[test]
    fn button_and_surface_styles_resolve_morphing_and_halo() -> Result<(), vstrem_tokens::TokenError>
    {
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
        assert!(
            (resolve_font_axis(&dims, FontRole::TelemetryMono).mono - 1.0).abs() < f32::EPSILON
        );
        assert!(
            (evaluate_spring_progress(dims.springs.spatial_spring_fast, 0.0)).abs() < f32::EPSILON
        );
        assert!(
            (evaluate_spring_progress(dims.springs.spatial_spring_fast, 1.0) - 1.0).abs()
                < f32::EPSILON
        );
        Ok(())
    }
}
