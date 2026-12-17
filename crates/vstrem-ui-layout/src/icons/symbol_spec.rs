//! Parameterized Material Symbols specification, CDN URL builder, and declarative icon node.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use vstrem_domain::I18nKey;

use super::axes::{
    MaterialSymbolGrade, MaterialSymbolOpticalSize, MaterialSymbolStyle, MaterialSymbolWeight,
    glyph_to_material_name,
};
use crate::roles::{IconGlyph, InteractionState, WidgetId};

/// Parameterized Material Symbols icon descriptor (name + roundness + fill + weight + grade + opsz).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MaterialSymbolSpec {
    /// Official Google Material Symbols `snake_case` icon name (e.g. `"play_arrow"`, `"home"`).
    pub name: String,
    /// Family roundness (`Outlined`, `Rounded`, `Sharp`).
    pub style: MaterialSymbolStyle,
    /// Stroke weight (`100..=700`).
    pub weight: MaterialSymbolWeight,
    /// Optical grade (`-25`, `0`, `200`).
    pub grade: MaterialSymbolGrade,
    /// Optical size (`20`, `24`, `40`, `48`).
    pub optical_size: MaterialSymbolOpticalSize,
    /// `FILL` axis (`false` = outlined, `true` = filled).
    pub filled: bool,
}

fn is_valid_symbol_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

impl MaterialSymbolSpec {
    /// Creates a new `Rounded`, `W400`, `Normal`, `24px`, unfilled [`MaterialSymbolSpec`].
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            style: MaterialSymbolStyle::Rounded,
            weight: MaterialSymbolWeight::W400,
            grade: MaterialSymbolGrade::Normal,
            optical_size: MaterialSymbolOpticalSize::Px24,
            filled: false,
        }
    }

    /// Creates a [`MaterialSymbolSpec`] from a semantic [`IconGlyph`] with `filled` state.
    #[must_use]
    pub fn from_glyph(glyph: IconGlyph, filled: bool) -> Self {
        Self::new(glyph_to_material_name(glyph)).with_filled(filled)
    }

    /// Sets the corner geometry / roundness [`MaterialSymbolStyle`].
    #[must_use]
    pub const fn with_style(mut self, style: MaterialSymbolStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the `FILL` axis (`true` = filled, `false` = outlined).
    #[must_use]
    pub const fn with_filled(mut self, filled: bool) -> Self {
        self.filled = filled;
        self
    }

    /// Sets the stroke weight axis (`W100..=W700`).
    #[must_use]
    pub const fn with_weight(mut self, weight: MaterialSymbolWeight) -> Self {
        self.weight = weight;
        self
    }

    /// Sets the optical grade axis (`Low`, `Normal`, `High`).
    #[must_use]
    pub const fn with_grade(mut self, grade: MaterialSymbolGrade) -> Self {
        self.grade = grade;
        self
    }

    /// Sets the optical size (`20`, `24`, `40`, `48`).
    #[must_use]
    pub const fn with_optical_size(mut self, optical_size: MaterialSymbolOpticalSize) -> Self {
        self.optical_size = optical_size;
        self
    }

    /// Builds the canonical Google Fonts CDN axes segment (e.g. `"default"`, `"wght600fill1"`).
    #[must_use]
    pub fn axes_segment(&self) -> String {
        let mut seg = String::new();
        if self.weight != MaterialSymbolWeight::W400 {
            let _ = write!(seg, "wght{}", self.weight.value());
        }
        seg.push_str(self.grade.cdn_token());
        if self.filled {
            seg.push_str("fill1");
        }
        if seg.is_empty() {
            "default".to_owned()
        } else {
            seg
        }
    }

    /// Returns the official Google Fonts CDN SVG URL, or `None` if `self.name` is invalid.
    #[must_use]
    pub fn cdn_url(&self) -> Option<String> {
        if !is_valid_symbol_name(&self.name) {
            return None;
        }
        Some(format!(
            "https://fonts.gstatic.com/s/i/short-term/release/materialsymbols{}/{}/{}/{}px.svg",
            self.style.slug(),
            self.name,
            self.axes_segment(),
            self.optical_size.px()
        ))
    }

    /// Returns a safe relative disk cache path for this parameterized SVG.
    #[must_use]
    pub fn cache_rel_path(&self) -> Option<String> {
        if !is_valid_symbol_name(&self.name) {
            return None;
        }
        Some(format!(
            "{}/{}/{}_{}px.svg",
            self.style.slug(),
            self.name,
            self.axes_segment(),
            self.optical_size.px()
        ))
    }
}

/// Declarative layout node rendering any dynamically fetched, parameterized Material Symbol.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MaterialIconNode {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Parameterized Material Symbol specification.
    pub spec: MaterialSymbolSpec,
    /// Accessible description key.
    pub label: I18nKey,
    /// Current interaction state.
    pub state: InteractionState,
}

#[cfg(test)]
mod tests {
    use super::MaterialSymbolSpec;
    use crate::icons::axes::{
        MaterialSymbolGrade, MaterialSymbolOpticalSize, MaterialSymbolStyle, MaterialSymbolWeight,
    };
    use crate::roles::IconGlyph;

    #[test]
    fn builds_valid_cdn_urls_and_rejects_unsafe_names() {
        let spec = MaterialSymbolSpec::new("play_arrow")
            .with_style(MaterialSymbolStyle::Rounded)
            .with_weight(MaterialSymbolWeight::W600)
            .with_grade(MaterialSymbolGrade::High)
            .with_optical_size(MaterialSymbolOpticalSize::Px40)
            .with_filled(true);
        assert_eq!(spec.axes_segment(), "wght600grad200fill1");
        assert_eq!(
            spec.cdn_url().as_deref(),
            Some(
                "https://fonts.gstatic.com/s/i/short-term/release/materialsymbolsrounded/play_arrow/wght600grad200fill1/40px.svg"
            )
        );
        assert_eq!(
            spec.cache_rel_path().as_deref(),
            Some("rounded/play_arrow/wght600grad200fill1_40px.svg")
        );
        let default_spec = MaterialSymbolSpec::from_glyph(IconGlyph::Camera, false);
        assert_eq!(default_spec.axes_segment(), "default");
        assert!(MaterialSymbolSpec::new("../etc/passwd").cdn_url().is_none());
        assert!(MaterialSymbolSpec::new("").cache_rel_path().is_none());
    }
}
