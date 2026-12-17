//! Atomic UI primitives (`height >= vr_min_hit_target` = `56px` mandatory).

use serde::{Deserialize, Serialize};
use vstrem_domain::{I18nKey, ThresholdComparator};

use super::roles::{DecoratorButtonVariant, IconGlyph, InteractionState, MediaAspect, WidgetId};

/// M3 Expressive Decorator Button (`56px` height, `9999px` pill -> `14px` squircle on press).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DecoratorButton {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Visible and accessible label key.
    pub label: I18nKey,
    /// Leading rounded icon decorator.
    pub icon: IconGlyph,
    /// M3 Expressive visual variant.
    pub variant: DecoratorButtonVariant,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Compact M3 Icon Button (`56x56px` minimum hit target).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IconButton {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible label key.
    pub label: I18nKey,
    /// Icon glyph.
    pub icon: IconGlyph,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Unambiguous M3 Switch (`56px` touch zone, zero internal `ON/OFF` text).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UnambiguousSwitch {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// External left-aligned label key.
    pub label: I18nKey,
    /// Current boolean toggle state (rendered via checkmark inside thumb, never `ON/OFF` text).
    pub checked: bool,
    /// Current interaction state.
    pub state: InteractionState,
}

/// `56x56px` mathematical comparator operator button cycling `>=` vs `<=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ComparatorButton {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Active comparison operator (`GreaterOrEqual` / `LessOrEqual`).
    pub comparator: ThresholdComparator,
    /// Current interaction state.
    pub state: InteractionState,
}

impl ComparatorButton {
    /// Returns the accessible [`I18nKey`] describing the active comparator operator.
    #[must_use]
    pub const fn accessible_label(self) -> I18nKey {
        match self.comparator {
            ThresholdComparator::GreaterOrEqual => I18nKey::ComparatorGreaterEqual,
            ThresholdComparator::LessOrEqual => I18nKey::ComparatorLessEqual,
        }
    }
}

/// Rounded media preview container (`18px` radius, `16:9` or `1:1`) for VRM & Prop thumbnails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RoundedMediaThumbnail {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible description key.
    pub label: I18nKey,
    /// `16:9` or `1:1` aspect ratio.
    pub aspect: MediaAspect,
    /// Optional bottom metadata pill key.
    pub badge: Option<I18nKey>,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Compact pill status badge with status dot and tabular `Recursive Mono` readout.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TelemetryBadge {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Semantic label key.
    pub label: I18nKey,
    /// Monospace metric readout (e.g. `"120 FPS"`, `":9000"`).
    pub value_text: String,
    /// Whether the monitored subsystem is active/healthy.
    pub active: bool,
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{I18nKey, ThresholdComparator};

    use super::super::roles::{InteractionState, WidgetId};
    use super::ComparatorButton;

    #[test]
    fn comparator_button_maps_accessible_label() {
        let ge = ComparatorButton {
            id: WidgetId(1),
            comparator: ThresholdComparator::GreaterOrEqual,
            state: InteractionState::Resting,
        };
        assert_eq!(ge.accessible_label(), I18nKey::ComparatorGreaterEqual);

        let le = ComparatorButton {
            comparator: ThresholdComparator::LessOrEqual,
            ..ge
        };
        assert_eq!(le.accessible_label(), I18nKey::ComparatorLessEqual);
    }
}
