//! Atomic UI primitives (`height >= vr_min_hit_target` = `56px` mandatory).

use serde::{Deserialize, Serialize};
use vstrem_domain::ThresholdComparator;
use vstrem_i18n::I18nKey;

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

/// Parameterized Fluent template (`I18nKey` + named string arguments) for pure layout nodes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LocalizedTemplate {
    /// Fluent message key.
    pub key: I18nKey,
    /// Named interpolation arguments passed to `FluentLocalizer::format_with_args`.
    pub args: Vec<(String, String)>,
}

impl LocalizedTemplate {
    /// Creates a [`LocalizedTemplate`] from a key and string-pair arguments.
    #[must_use]
    pub fn new(key: I18nKey, pairs: &[(&str, &str)]) -> Self {
        Self {
            key,
            args: pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        }
    }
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
    /// Optional Fluent-formatted value template (overrides `value_text` when present).
    pub value_template: Option<LocalizedTemplate>,
    /// Whether the monitored subsystem is active/healthy.
    pub active: bool,
}

/// Material Design 3 Badge variant anchored to an icon or navigation destination.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum M3BadgeKind {
    /// Small `8px` unread / active status indicator dot.
    SmallDot,
    /// Large `16px` pill displaying up to 4 characters (e.g. `"3"`, `"10"`, `"99+"`).
    LargeCount(String),
}

/// Icon destination with an optional Material Design 3 anchored [`M3BadgeKind`] overlay.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AnchoredBadge {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Underlying icon glyph (e.g. `Camera`, `Face`, `System`).
    pub icon: IconGlyph,
    /// Label rendered underneath the icon.
    pub label: I18nKey,
    /// Optional M3 small dot or large count badge anchored to the icon top-right.
    pub badge: Option<M3BadgeKind>,
    /// Whether this destination is currently active/selected (shows M3 active pill).
    pub selected: bool,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Material Design 3 Expressive Chip variant (`Filter`, `Input`, `Assist`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum M3ChipKind {
    /// Filter chip (`✓` checkmark + tonal `secondary_container` fill when selected; `1px` outline when unselected).
    #[default]
    Filter,
    /// Input chip (optional leading icon + label + trailing `×` close icon).
    Input,
    /// Assist chip (leading icon + label + `1px` outline).
    Assist,
}

/// Material Design 3 Expressive Chip (`8px` radius, `36px` visual pill inside `56px` VR hit target).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MaterialChip {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Visible and accessible label key.
    pub label: I18nKey,
    /// Optional leading Material Symbol icon glyph.
    pub icon: Option<IconGlyph>,
    /// M3 Chip kind (`Filter` / `Input` / `Assist`).
    pub kind: M3ChipKind,
    /// Active selection state (`Filter` shows leading checkmark + tonal fill).
    pub selected: bool,
    /// Current interaction state.
    pub state: InteractionState,
}

#[cfg(test)]
mod tests {
    use vstrem_domain::ThresholdComparator;
    use vstrem_i18n::I18nKey;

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
