//! Parsimonious UI molecules: `SliderMolecule`, `SegmentedGroupMolecule`, `ExpressionDetectEditTile`, `StagingCommitBar`.

use serde::{Deserialize, Serialize};
use vstrem_domain::{GhostThreshold, UnitFloat};
use vstrem_i18n::I18nKey;

use super::roles::{IconGlyph, InteractionState, SegmentedGroupKind, WidgetId};

/// Single notch specification for [`SliderKind::DiscreteNotchedIcon`] (`3..=6` detents).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NotchSpec {
    /// Dedicated rounded icon for this detent.
    pub icon: IconGlyph,
    /// Caption key rendered underneath the detent.
    pub caption: I18nKey,
}

/// Parametric variants of [`SliderMolecule`], all scroll-wheel first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SliderKind {
    /// Horizontal thick scroll slider flanked by `[-]` / `[+]` VR stepper buttons.
    VrStepperHorizontal {
        /// Normalized value in `[0.0, 1.0]`.
        value: UnitFloat,
    },
    /// Vertical thick scroll slider flanked by `[+]` (top) / `[-]` (bottom) VR stepper buttons.
    VrStepperVertical {
        /// Normalized value in `[0.0, 1.0]`.
        value: UnitFloat,
    },
    /// Snapped thick track with `3..=6` icon+caption detents (e.g. aspect ratios, wind presets).
    DiscreteNotchedIcon {
        /// Currently active detent index.
        selected_index: usize,
        /// Ordered detent specifications (`3..=6`).
        notches: Vec<NotchSpec>,
    },
    /// Dual-value calibration molecule: `ComparatorButton` + live Cyan ghost bar + Magenta threshold.
    GhostThresholdComparator {
        /// Live incoming raw tracking telemetry in `[0.0, 1.0]`.
        live_value: UnitFloat,
        /// Threshold comparator & trigger point rule.
        rule: GhostThreshold,
    },
}

/// Single parametric slider molecule covering all 4 `DESIGN.md` slider patterns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SliderMolecule {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible label key.
    pub label: I18nKey,
    /// Parametric slider variant.
    pub kind: SliderKind,
    /// Current interaction state.
    pub state: InteractionState,
    /// Enforces direct mouse-wheel / VR thumbstick scroll response when hovered.
    pub scroll_wheel_first: bool,
}

impl SliderMolecule {
    /// Constructs a scroll-wheel-first [`SliderMolecule`].
    #[must_use]
    pub const fn new(id: WidgetId, label: I18nKey, kind: SliderKind) -> Self {
        Self {
            id,
            label,
            kind,
            state: InteractionState::Resting,
            scroll_wheel_first: true,
        }
    }

    /// Returns `true` when this slider uses vertical orientation.
    #[must_use]
    pub const fn is_vertical(&self) -> bool {
        matches!(self.kind, SliderKind::VrStepperVertical { .. })
    }
}

/// Single segment item inside [`SegmentedGroupMolecule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SegmentedItem {
    /// Stable segment widget identifier.
    pub id: WidgetId,
    /// Segment label key.
    pub label: I18nKey,
    /// Segment icon glyph.
    pub icon: IconGlyph,
}

/// Single parametric segmented group covering `ExclusiveConnectedButtonGroup` and `CustomSegmentedChip`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SegmentedGroupMolecule {
    /// Stable group widget identifier.
    pub id: WidgetId,
    /// Accessible group label key.
    pub role_label: I18nKey,
    /// Exclusive connected group vs custom segmented chip (`Hairline` / `Dot` / `SplitCut`).
    pub kind: SegmentedGroupKind,
    /// Ordered segments (`>= 2`).
    pub items: Vec<SegmentedItem>,
    /// Active selected segment index.
    pub selected_index: usize,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Dual-signal expression card combining live Green detection and Cyan edit target border.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ExpressionDetectEditTile {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Expression label key.
    pub label: I18nKey,
    /// Live incoming expression weight in `[0.0, 1.0]`.
    pub live_intensity: UnitFloat,
    /// Pulsing Secondary Green live detection signal.
    pub live_detected: bool,
    /// `2px` Primary Cyan active edit target border.
    pub is_edit_target: bool,
}

/// Floating Safe-Stream Staging pill (`DiscardDraft` / `CommitToLive`) visible when `pending_count > 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StagingCommitBar {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Number of staged draft differences (`BroadcastStore::staged_diff_count`).
    pub pending_count: usize,
    /// Current interaction state.
    pub state: InteractionState,
}

#[cfg(test)]
mod tests {
    use vstrem_domain::UnitFloat;
    use vstrem_i18n::I18nKey;

    use super::{SliderKind, SliderMolecule, WidgetId};

    #[test]
    fn slider_molecule_is_scroll_wheel_first_and_tracks_orientation() {
        let horiz = SliderMolecule::new(
            WidgetId(1),
            I18nKey::SliderValueRole,
            SliderKind::VrStepperHorizontal {
                value: UnitFloat::clamped(0.5),
            },
        );
        assert!(horiz.scroll_wheel_first);
        assert!(!horiz.is_vertical());

        let vert = SliderMolecule::new(
            WidgetId(2),
            I18nKey::SliderValueRole,
            SliderKind::VrStepperVertical {
                value: UnitFloat::clamped(0.5),
            },
        );
        assert!(vert.is_vertical());
    }
}
