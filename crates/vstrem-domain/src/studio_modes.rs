//! Typed selector modes & ocular clamp rules for Studio inspector screens (`04, 06, 07, 08, 12`).

use serde::{Deserialize, Serialize};

use super::primitives::UnitFloat;

/// Mathematical trigger operator for Ghost-Threshold comparator sliders (`≥` vs `≤`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThresholdComparator {
    /// Fires when `live_value >= threshold` (`≥`).
    #[default]
    GreaterOrEqual,
    /// Fires when `live_value <= threshold` (`≤`).
    LessOrEqual,
}

impl ThresholdComparator {
    /// Toggles between `≥` and `≤`.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::GreaterOrEqual => Self::LessOrEqual,
            Self::LessOrEqual => Self::GreaterOrEqual,
        }
    }

    /// Evaluates whether `live_value` satisfies this comparator against `threshold`.
    #[must_use]
    pub fn triggers(self, live_value: UnitFloat, threshold: UnitFloat) -> bool {
        match self {
            Self::GreaterOrEqual => live_value.get() >= threshold.get(),
            Self::LessOrEqual => live_value.get() <= threshold.get(),
        }
    }
}

/// Ghost-Threshold calibration rule for an expression trigger (`screen-06`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GhostThreshold {
    /// Trigger comparison operator (`≥` or `≤`).
    pub comparator: ThresholdComparator,
    /// Interactive threshold trigger point in `[0.0, 1.0]`.
    pub threshold: UnitFloat,
    /// Suppresses automatic blinking while this expression is triggered.
    pub disable_blink_while_active: bool,
}

impl GhostThreshold {
    /// Returns `true` when the live tracking value activates this threshold rule.
    #[must_use]
    pub fn is_triggered(self, live_value: UnitFloat) -> bool {
        self.comparator.triggers(live_value, self.threshold)
    }
}

/// Active 3D bone gizmo manipulation mode (`screen-04`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum BoneGizmoMode {
    /// Spherical Euler rotation gizmo (`5403`).
    #[default]
    Rotate,
    /// Local axis translation gizmo (`5404`).
    Translate,
}

impl BoneGizmoMode {
    /// Returns the segmented control index (`0..=1`).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Rotate => 0,
            Self::Translate => 1,
        }
    }
}

/// Active face-tracking input source on `screen-06` (`5611`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum FaceCameraSource {
    /// Local webcam / `vstrem-camd` tracker (`5612`).
    #[default]
    Webcam,
    /// External VMC / VRCFT OSC stream (`5613`).
    Vmc,
}

impl FaceCameraSource {
    /// Returns the segmented control index (`0..=1`).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Webcam => 0,
            Self::Vmc => 1,
        }
    }
}

/// Expression superposition blend mode on `screen-08` (`5806`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ExpressionBlendMode {
    /// Additive superposition of tracked + emotion weights (`5807`).
    #[default]
    Additive,
    /// Multiplicative attenuation (`5808`).
    Multiplicative,
    /// Exclusive override when emotion weight exceeds threshold (`5809`).
    Exclusive,
}

impl ExpressionBlendMode {
    /// Returns the segmented control index (`0..=2`).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Additive => 0,
            Self::Multiplicative => 1,
            Self::Exclusive => 2,
        }
    }
}

/// 3D prop anchor gizmo mode on `screen-12` (`6214`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PropGizmoMode {
    /// 3-axis translation gizmo (`6215`).
    #[default]
    Move,
    /// Uniform scale gizmo (`6216`).
    Scale,
    /// Combined translation + scale gizmo (`6217`).
    MoveScale,
}

impl PropGizmoMode {
    /// Returns the segmented control index (`0..=2`).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Move => 0,
            Self::Scale => 1,
            Self::MoveScale => 2,
        }
    }
}

/// Distinct Ghost-Threshold ocular clamp rules for `screen-07` (`5711`, `5712`, `5713`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OcularClamps {
    /// Left eyelid closure clamp rule (`5711`).
    pub blink_left: GhostThreshold,
    /// Right eyelid closure clamp rule (`5712`).
    pub blink_right: GhostThreshold,
    /// Vertical gaze pitch clamp rule (`5713`).
    pub look_up_down: GhostThreshold,
}

const fn default_clamp(threshold: f32) -> GhostThreshold {
    GhostThreshold {
        comparator: ThresholdComparator::LessOrEqual,
        threshold: UnitFloat::clamped(threshold),
        disable_blink_while_active: false,
    }
}

impl OcularClamps {
    /// Canonical studio defaults (`0.85` eyelids, `0.75` vertical gaze).
    pub const DEFAULT: Self = Self {
        blink_left: default_clamp(0.85),
        blink_right: default_clamp(0.85),
        look_up_down: default_clamp(0.75),
    };
}

impl Default for OcularClamps {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BoneGizmoMode, ExpressionBlendMode, FaceCameraSource, OcularClamps, PropGizmoMode,
    };

    #[test]
    fn studio_modes_map_to_distinct_indices_and_clamps() {
        assert_eq!(BoneGizmoMode::Rotate.index(), 0);
        assert_eq!(BoneGizmoMode::Translate.index(), 1);
        assert_eq!(FaceCameraSource::Webcam.index(), 0);
        assert_eq!(FaceCameraSource::Vmc.index(), 1);
        assert_eq!(ExpressionBlendMode::Additive.index(), 0);
        assert_eq!(ExpressionBlendMode::Multiplicative.index(), 1);
        assert_eq!(ExpressionBlendMode::Exclusive.index(), 2);
        assert_eq!(PropGizmoMode::Move.index(), 0);
        assert_eq!(PropGizmoMode::Scale.index(), 1);
        assert_eq!(PropGizmoMode::MoveScale.index(), 2);

        let clamps = OcularClamps::default();
        assert!((clamps.blink_left.threshold.get() - 0.85).abs() < 1e-5);
        assert!((clamps.blink_right.threshold.get() - 0.85).abs() < 1e-5);
        assert!((clamps.look_up_down.threshold.get() - 0.75).abs() < 1e-5);
    }
}
