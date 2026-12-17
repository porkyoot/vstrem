//! Canonical CIELAB `L*a*b*` Solarized and M3E visual tokens for `vstrem`.

mod dimensions;
mod error;
mod lab;
mod motion_framing;
mod numeric;
mod palette_tokens;
mod scales;
mod telemetry_tokens;
mod theme_palette;
mod typography;
mod wcag;

pub use dimensions::{DensityScale, DensityTokens, M3eDimensions};
pub use error::TokenError;
pub use lab::{LabColor, LinearSrgb, Srgb8, delta_e};
pub use motion_framing::{AspectRatioSpec, AspectRatioTokens, SpringSpec, SpringTokens};
pub use numeric::{
    f32_to_u8_round, f32_to_u32_round_clamped, f32_to_u32_trunc, f32_to_usize_round_clamped,
    f64_to_f32,
};
pub use palette_tokens::PaletteTokens;
pub use scales::{RadiiScale, SpacingScale, SplitStageProportions};
pub use telemetry_tokens::TelemetryTokens;
pub use theme_palette::ThemePalette;
pub use typography::{RecursiveAxisProfile, TextStyleSpec, TypographyScale, TypographyTokens};
pub use wcag::{
    WCAG_AA_TEXT_MIN, WCAG_AA_UI_MIN, contrast_ratio, relative_luminance, validate_theme_wcag,
};
