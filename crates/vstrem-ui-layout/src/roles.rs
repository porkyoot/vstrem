//! Semantic layout roles, interaction states, and hit-target descriptors (`Mise en page`).

use serde::{Deserialize, Serialize};
use vstrem_i18n::I18nKey;

use super::z_layer::ZLayer;

/// Stable node identifier shared across `taffy` layout, `accesskit` tree, and UI events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct WidgetId(pub u64);

/// Anatomical sub-box kind recorded for composite controls (`UnambiguousSwitch`, `SliderMolecule`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AnatomyPart {
    /// Dedicated visible label sub-node paired with the control.
    VisibleLabel,
    /// Slider thick track sub-box.
    SliderTrack,
    /// Slider `[-]` / `[+]` stepper buttons.
    SliderSteppers,
    /// Discrete slider icon+caption notches.
    SliderNotches,
}

/// Interaction state of a UI node projected to `vstrem-ui-theme` without colors in layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum InteractionState {
    /// Default resting state.
    #[default]
    Resting,
    /// Desktop pointer hover.
    Hovered,
    /// VR laser-pointer ray entry (`2px` Cyan focus halo).
    VrFocused,
    /// Active pointer/trigger press (`9999px -> 14px` morphing).
    Pressed,
    /// Active selected mode/item.
    Selected,
    /// Non-interactive disabled control.
    Disabled,
}

impl InteractionState {
    /// Returns `true` when the control is disabled.
    #[must_use]
    pub const fn is_disabled(self) -> bool {
        matches!(self, Self::Disabled)
    }

    /// Returns `true` when the control is selected.
    #[must_use]
    pub const fn is_selected(self) -> bool {
        matches!(self, Self::Selected)
    }
}

/// Four Material Design 3 Expressive button variants (`DESIGN.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DecoratorButtonVariant {
    /// Primary Filled (Cyan).
    #[default]
    PrimaryFilled,
    /// Secondary Tonal (Green).
    SecondaryTonal,
    /// Tertiary Expressive (Magenta).
    TertiaryExpressive,
    /// Outlined (`outline_variant`).
    Outlined,
}

/// Semantic tonal surface elevation role resolved by `vstrem-ui-theme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SurfaceRole {
    /// Main stage backdrop (`Base03`).
    #[default]
    Canvas,
    /// Level 1 Navigation Rail (`Base02`).
    NavRail,
    /// Level 2 nested tonal inspector card (`#0d404e`).
    InspectorCard,
    /// Level 3 floating toolbar (`#134b5b`).
    FloatingToolbar,
    /// Draggable Live Stream `PiP` monitor frame.
    LivePip,
}

/// Semantic icon glyph identifier (resolved by the painter to Material Symbols Rounded).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IconGlyph {
    /// Broadcast / virtual camera lens.
    Camera,
    /// Humanoid avatar figure.
    Avatar,
    /// Face / expression tracking.
    Face,
    /// Wind / lighting ambiance.
    Ambiance,
    /// 3D props & particle FX.
    PropsFx,
    /// System telemetry & terminal.
    System,
    /// Stepper decrement (`-`).
    Minus,
    /// Stepper increment (`+`).
    Plus,
    /// Switch active checkmark.
    Check,
    /// Inspector collapse/expand chevron.
    Chevron,
    /// Playback start.
    Play,
    /// Playback pause.
    Pause,
    /// Discard staged draft.
    Discard,
    /// Commit staged draft to live.
    Commit,
    /// Solarized Dark / Light toggle.
    ThemeMode,
    /// Aspect ratio framing.
    AspectRatio,
    /// Wind direction/preset.
    Wind,
    /// Key light direction.
    Light,
    /// Particle emitter.
    Particles,
}

/// Aspect ratio preset for `RoundedMediaThumbnail`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MediaAspect {
    /// `16:9` widescreen thumbnail.
    #[default]
    Ratio16x9,
    /// `1:1` square portrait thumbnail.
    Square1x1,
}

/// Domain separator style for `CustomSegmentedChip`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SegmentedSeparator {
    /// `1px` hairline divider.
    #[default]
    Hairline,
    /// Centered dot separator.
    Dot,
    /// `3px` split-cut gap with `6px` inner corners.
    SplitCut,
}

/// Parametric kind for `SegmentedGroupMolecule`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SegmentedGroupKind {
    /// Mutually exclusive connected button group (outer pill, inner `6px` seams).
    #[default]
    ExclusiveConnected,
    /// Multi-part horizontal segmented chip with configurable separator.
    CustomChip(SegmentedSeparator),
}

/// Computed layout bounding rectangle for a widget node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControlBounds {
    /// Node identifier.
    pub id: WidgetId,
    /// Left X coordinate in logical `dp`.
    pub x: f32,
    /// Top Y coordinate in logical `dp`.
    pub y: f32,
    /// Solved width in logical `dp`.
    pub width: f32,
    /// Solved height in logical `dp`.
    pub height: f32,
    /// Minimum required interactive hit-target height (`vr_min_hit_target` or toolbar height).
    pub min_hit_height: f32,
    /// Accessible label key for this node.
    pub label: I18nKey,
    /// Deterministic z-layer (`StageBackground` vs `Chrome`).
    pub z_layer: ZLayer,
}

impl ControlBounds {
    /// Returns `true` when this rectangle overlaps `other` with non-zero area.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        const EPS: f32 = 0.01;
        let x_overlap = self.x + EPS < other.x + other.width && other.x + EPS < self.x + self.width;
        let y_overlap =
            self.y + EPS < other.y + other.height && other.y + EPS < self.y + self.height;
        x_overlap && y_overlap
    }
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::I18nKey;

    use super::{ControlBounds, InteractionState, WidgetId, ZLayer};

    fn box_at(id: u64, x: f32, y: f32) -> ControlBounds {
        ControlBounds {
            id: WidgetId(id),
            x,
            y,
            width: 56.0,
            height: 56.0,
            min_hit_height: 56.0,
            label: I18nKey::NavLive,
            z_layer: ZLayer::Chrome,
        }
    }

    #[test]
    fn interaction_state_and_bounds_overlap_work() {
        assert!(InteractionState::Disabled.is_disabled());
        assert!(!InteractionState::Resting.is_disabled());
        assert!(InteractionState::Selected.is_selected());
        assert!(!InteractionState::Hovered.is_selected());

        let a = box_at(1, 0.0, 0.0);
        let right_touch = box_at(2, 56.0, 0.0);
        let right_eps = box_at(2, 55.99, 0.0);
        let right_overlap = box_at(3, 55.9, 0.0);
        let below_touch = box_at(4, 0.0, 56.0);
        let below_eps = box_at(4, 0.0, 55.99);
        let below_overlap = box_at(5, 0.0, 55.9);
        assert!(!a.overlaps(&right_touch) && !right_touch.overlaps(&a));
        assert!(!a.overlaps(&right_eps) && !right_eps.overlaps(&a));
        assert!(a.overlaps(&right_overlap));
        assert!(!a.overlaps(&below_touch) && !below_touch.overlaps(&a));
        assert!(!a.overlaps(&below_eps) && !below_eps.overlaps(&a));
        assert!(a.overlaps(&below_overlap));
    }
}
