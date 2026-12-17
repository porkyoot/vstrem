//! Plane 3 (`Forme`) pure CIELAB -> sRGB/`wgpu` resolver, tonal elevation, and M3E state styling.

mod color;
mod node_styles;
mod resolver;
mod state_style;

pub use color::{ResolvedTonalSurfaces, ThemeColor, resolve_tonal_surfaces};
pub use resolver::{ResolvedTheme, StyledTree};
pub use state_style::{
    FocusHalo, FontRole, ResolvedWidgetStyle, evaluate_spring_progress, resolve_button_style,
    resolve_corner_radius, resolve_focus_halo, resolve_font_axis, resolve_surface_style,
};
