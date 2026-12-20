//! Variable font axes (`style`, `weight`, `grade`, `optical_size`) for Google Material Symbols.

use serde::{Deserialize, Serialize};

use crate::roles::IconGlyph;

impl IconGlyph {
    /// All 19 semantic icon glyph variants in canonical declaration order.
    pub const ALL: [Self; 19] = [
        Self::Camera,
        Self::Avatar,
        Self::Face,
        Self::Ambiance,
        Self::PropsFx,
        Self::System,
        Self::Minus,
        Self::Plus,
        Self::Check,
        Self::Chevron,
        Self::Play,
        Self::Pause,
        Self::Discard,
        Self::Commit,
        Self::ThemeMode,
        Self::AspectRatio,
        Self::Wind,
        Self::Light,
        Self::Particles,
    ];
}

/// Corner geometry family (controls roundness of Material Symbols).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MaterialSymbolStyle {
    /// Clean geometric outlines.
    Outlined,
    /// Soft rounded corners and terminals (Material 3 Expressive default).
    #[default]
    Rounded,
    /// Crisp angular 90° corners.
    Sharp,
}

impl MaterialSymbolStyle {
    /// Material Symbols family slug (`outlined` | `rounded` | `sharp`).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Outlined => "outlined",
            Self::Rounded => "rounded",
            Self::Sharp => "sharp",
        }
    }
}

/// Stroke weight variable axis (`wght` `100..=700`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MaterialSymbolWeight {
    /// Thin (`100`).
    W100,
    /// Extra-light (`200`).
    W200,
    /// Light (`300`).
    W300,
    /// Regular (`400`, default).
    #[default]
    W400,
    /// Medium (`500`).
    W500,
    /// Semi-bold (`600`).
    W600,
    /// Bold (`700`).
    W700,
}

impl MaterialSymbolWeight {
    /// Numeric `wght` value (`100..=700`).
    #[must_use]
    pub const fn value(self) -> u16 {
        match self {
            Self::W100 => 100,
            Self::W200 => 200,
            Self::W300 => 300,
            Self::W400 => 400,
            Self::W500 => 500,
            Self::W600 => 600,
            Self::W700 => 700,
        }
    }
}

/// Optical grade variable axis (`GRAD` `-25` / `0` / `200`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MaterialSymbolGrade {
    /// Low emphasis (`-25`, ideal for dark themes).
    Low,
    /// Standard grade (`0`).
    #[default]
    Normal,
    /// High emphasis (`200`).
    High,
}

impl MaterialSymbolGrade {
    /// Variable `grad` axis token (empty for `Normal`).
    #[must_use]
    pub const fn cdn_token(self) -> &'static str {
        match self {
            Self::Low => "gradN25",
            Self::Normal => "",
            Self::High => "grad200",
        }
    }
}

/// Optical size variable axis (`opsz` `20` / `24` / `40` / `48`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MaterialSymbolOpticalSize {
    /// Compact `20px`.
    Px20,
    /// Standard `24px`.
    #[default]
    Px24,
    /// Large `40px`.
    Px40,
    /// Display `48px`.
    Px48,
}

impl MaterialSymbolOpticalSize {
    /// Optical size in pixels.
    #[must_use]
    pub const fn px(self) -> u8 {
        match self {
            Self::Px20 => 20,
            Self::Px24 => 24,
            Self::Px40 => 40,
            Self::Px48 => 48,
        }
    }
}

const fn nav_glyph_name(glyph: IconGlyph) -> &'static str {
    match glyph {
        IconGlyph::Camera => "videocam",
        IconGlyph::Avatar => "person",
        IconGlyph::Face => "face",
        IconGlyph::Ambiance => "wb_sunny",
        IconGlyph::PropsFx => "auto_awesome",
        _ => "terminal",
    }
}

const fn control_glyph_name(glyph: IconGlyph) -> &'static str {
    match glyph {
        IconGlyph::Minus => "remove",
        IconGlyph::Plus => "add",
        IconGlyph::Check => "check",
        IconGlyph::Chevron => "chevron_right",
        IconGlyph::Play => "play_arrow",
        _ => "pause",
    }
}

const fn stage_glyph_name(glyph: IconGlyph) -> &'static str {
    match glyph {
        IconGlyph::Discard => "close",
        IconGlyph::Commit => "check_circle",
        IconGlyph::ThemeMode => "dark_mode",
        IconGlyph::AspectRatio => "aspect_ratio",
        IconGlyph::Wind => "air",
        IconGlyph::Light => "light_mode",
        _ => "star",
    }
}

/// Bijectively maps a semantic [`IconGlyph`] via an exhaustive `match` to its distinct Material Symbol name.
#[must_use]
pub const fn glyph_to_material_name(glyph: IconGlyph) -> &'static str {
    match glyph {
        IconGlyph::Camera
        | IconGlyph::Avatar
        | IconGlyph::Face
        | IconGlyph::Ambiance
        | IconGlyph::PropsFx
        | IconGlyph::System => nav_glyph_name(glyph),
        IconGlyph::Minus
        | IconGlyph::Plus
        | IconGlyph::Check
        | IconGlyph::Chevron
        | IconGlyph::Play
        | IconGlyph::Pause => control_glyph_name(glyph),
        IconGlyph::Discard
        | IconGlyph::Commit
        | IconGlyph::ThemeMode
        | IconGlyph::AspectRatio
        | IconGlyph::Wind
        | IconGlyph::Light
        | IconGlyph::Particles => stage_glyph_name(glyph),
    }
}

/// Inverse lookup resolving a canonical Material Symbols name back to its [`IconGlyph`].
#[must_use]
pub fn material_name_to_glyph(name: &str) -> Option<IconGlyph> {
    IconGlyph::ALL
        .into_iter()
        .find(|&g| glyph_to_material_name(g) == name)
}

#[cfg(test)]
mod tests {
    use super::{
        MaterialSymbolGrade, MaterialSymbolOpticalSize, MaterialSymbolStyle, MaterialSymbolWeight,
        glyph_to_material_name, material_name_to_glyph,
    };
    use crate::roles::IconGlyph;

    #[test]
    fn resolves_all_material_symbol_axes_and_bijective_glyph_names() {
        assert_eq!(MaterialSymbolStyle::Outlined.slug(), "outlined");
        assert_eq!(MaterialSymbolStyle::Rounded.slug(), "rounded");
        assert_eq!(MaterialSymbolStyle::Sharp.slug(), "sharp");
        assert_eq!(MaterialSymbolWeight::W100.value(), 100);
        assert_eq!(MaterialSymbolWeight::W400.value(), 400);
        assert_eq!(MaterialSymbolWeight::W700.value(), 700);
        assert_eq!(MaterialSymbolGrade::Low.cdn_token(), "gradN25");
        assert_eq!(MaterialSymbolGrade::Normal.cdn_token(), "");
        assert_eq!(MaterialSymbolGrade::High.cdn_token(), "grad200");
        assert_eq!(MaterialSymbolOpticalSize::Px20.px(), 20);
        assert_eq!(MaterialSymbolOpticalSize::Px24.px(), 24);
        assert_eq!(MaterialSymbolOpticalSize::Px40.px(), 40);
        assert_eq!(MaterialSymbolOpticalSize::Px48.px(), 48);
        for glyph in IconGlyph::ALL {
            let name = glyph_to_material_name(glyph);
            assert_eq!(material_name_to_glyph(name), Some(glyph));
        }
        assert_eq!(material_name_to_glyph("unknown_symbol"), None);
    }
}
