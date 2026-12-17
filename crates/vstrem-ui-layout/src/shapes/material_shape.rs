//! All 35 official Material Design 3 Expressive shapes (`androidx.compose.material3.MaterialShapes`).

use serde::{Deserialize, Serialize};
use vstrem_domain::I18nKey;

use crate::roles::{InteractionState, WidgetId};

/// Complete 35-shape Material Design 3 Expressive library (`MaterialShapes`).
#[repr(u8)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
pub enum MaterialShape {
    /// Circle.
    #[default]
    Circle,
    /// Rounded square.
    Square,
    /// Slanted square.
    Slanted,
    /// Arch.
    Arch,
    /// Fan.
    Fan,
    /// Arrow.
    Arrow,
    /// Semi-circle.
    SemiCircle,
    /// Oval.
    Oval,
    /// Pill.
    Pill,
    /// Rounded triangle.
    Triangle,
    /// Diamond.
    Diamond,
    /// Clam-shell.
    ClamShell,
    /// Pentagon.
    Pentagon,
    /// Faceted gem.
    Gem,
    /// Sunny (8-point star).
    Sunny,
    /// Very sunny (8-point sharp).
    VerySunny,
    /// 4-sided cookie.
    Cookie4Sided,
    /// 6-sided cookie.
    Cookie6Sided,
    /// 7-sided cookie.
    Cookie7Sided,
    /// 9-sided cookie.
    Cookie9Sided,
    /// 12-sided cookie.
    Cookie12Sided,
    /// Ghostish.
    Ghostish,
    /// 4-leaf clover.
    Clover4Leaf,
    /// 8-leaf clover.
    Clover8Leaf,
    /// 12-point burst.
    Burst,
    /// 10-point soft burst.
    SoftBurst,
    /// 15-point boom.
    Boom,
    /// 16-point soft boom.
    SoftBoom,
    /// 8-petal flower.
    Flower,
    /// Puffy cloud.
    Puffy,
    /// Puffy diamond.
    PuffyDiamond,
    /// Pixelated circle.
    PixelCircle,
    /// Pixelated triangle.
    PixelTriangle,
    /// Bun.
    Bun,
    /// Heart.
    Heart,
}

impl MaterialShape {
    /// All 35 official Material 3 Expressive shapes in canonical order.
    pub const ALL: [Self; 35] = [
        Self::Circle,
        Self::Square,
        Self::Slanted,
        Self::Arch,
        Self::Fan,
        Self::Arrow,
        Self::SemiCircle,
        Self::Oval,
        Self::Pill,
        Self::Triangle,
        Self::Diamond,
        Self::ClamShell,
        Self::Pentagon,
        Self::Gem,
        Self::Sunny,
        Self::VerySunny,
        Self::Cookie4Sided,
        Self::Cookie6Sided,
        Self::Cookie7Sided,
        Self::Cookie9Sided,
        Self::Cookie12Sided,
        Self::Ghostish,
        Self::Clover4Leaf,
        Self::Clover8Leaf,
        Self::Burst,
        Self::SoftBurst,
        Self::Boom,
        Self::SoftBoom,
        Self::Flower,
        Self::Puffy,
        Self::PuffyDiamond,
        Self::PixelCircle,
        Self::PixelTriangle,
        Self::Bun,
        Self::Heart,
    ];

    const SLUGS: [&'static str; 35] = [
        "circle",
        "square",
        "slanted",
        "arch",
        "fan",
        "arrow",
        "semi-circle",
        "oval",
        "pill",
        "triangle",
        "diamond",
        "clam-shell",
        "pentagon",
        "gem",
        "sunny",
        "very-sunny",
        "cookie-4",
        "cookie-6",
        "cookie-7",
        "cookie-9",
        "cookie-12",
        "ghostish",
        "clover-4",
        "clover-8",
        "burst",
        "soft-burst",
        "boom",
        "soft-boom",
        "flower",
        "puffy",
        "puffy-diamond",
        "pixel-circle",
        "pixel-triangle",
        "bun",
        "heart",
    ];

    /// Stable kebab-case identifier for this shape.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        Self::SLUGS[self as usize]
    }
}

/// Pure declarative decorator cropping a thumbnail/surface to any of the 35 [`MaterialShape`]s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShapeCropDecorator {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Target Material 3 Expressive clipping shape.
    pub shape: MaterialShape,
    /// Accessible description key.
    pub label: I18nKey,
    /// Current interaction state.
    pub state: InteractionState,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::MaterialShape;

    #[test]
    fn all_35_material_shapes_have_unique_slugs() {
        assert_eq!(MaterialShape::ALL.len(), 35);
        let slugs: BTreeSet<&str> = MaterialShape::ALL.iter().map(|s| s.slug()).collect();
        assert_eq!(slugs.len(), 35);
        assert_eq!(MaterialShape::Heart.slug(), "heart");
        assert_eq!(MaterialShape::Cookie9Sided.slug(), "cookie-9");
    }
}
