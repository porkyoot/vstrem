//! Typed violation models and report structures for strict geometric `LayoutAudit`.

use serde::{Deserialize, Serialize};
use vstrem_domain::I18nKey;

use super::xray::XRayAuditReport;
pub use crate::roles::AnatomyPart;
use crate::roles::WidgetId;

/// Configuration for strict geometric layout auditing against a target window canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrictAuditConfig {
    /// Target window width in logical `dp` (e.g. `1600.0`).
    pub window_width: f32,
    /// Target window height in logical `dp` (e.g. `1000.0`).
    pub window_height: f32,
}

impl StrictAuditConfig {
    /// Standard desktop/VR reference canvas (`1600x1000`) from `SITE.md`.
    pub const STANDARD_1600X1000: Self = Self {
        window_width: 1600.0,
        window_height: 1000.0,
    };
}

/// Violation emitted when a control or surface extends outside `0..window_width` or `0..window_height`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowBoundsOverflow {
    /// Offending widget identifier.
    pub id: WidgetId,
    /// Solved left X coordinate (`dp`).
    pub x: f32,
    /// Solved top Y coordinate (`dp`).
    pub y: f32,
    /// Solved width (`dp`).
    pub width: f32,
    /// Solved height (`dp`).
    pub height: f32,
    /// Window width ceiling (`dp`).
    pub window_width: f32,
    /// Window height ceiling (`dp`).
    pub window_height: f32,
}

/// Violation emitted when estimated text + padding + icon width exceeds the widget box width.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TextTruncationViolation {
    /// Offending widget identifier.
    pub id: WidgetId,
    /// Localized label key that overflows its container.
    pub label: I18nKey,
    /// Estimated minimum required width (`dp`).
    pub required_width: f32,
    /// Actual solved available width (`dp`).
    pub available_width: f32,
}

/// Specific shell occupation invariant that failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ShellOccupationKind {
    /// `StudioNavRail` height is below `95%` of window height (`950px` on `1600x1000`).
    NavRailHeight,
    /// Main `StageViewportSlot` / TUI terminal width is below `60%` of window width.
    StageWidth,
    /// Main `StageViewportSlot` / TUI terminal height is below `90%` of window height.
    StageHeight,
}

/// Violation emitted when primary shell regions fail minimum viewport occupation ratios.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShellOccupationViolation {
    /// Offending shell widget identifier.
    pub id: WidgetId,
    /// Which occupation rule failed.
    pub kind: ShellOccupationKind,
    /// Actual solved dimension (`dp`).
    pub actual: f32,
    /// Required minimum dimension (`dp`).
    pub required: f32,
}

/// Specific anatomical defect on an interactive control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum OrphanControlKind {
    /// `UnambiguousSwitch` lacks a visible non-empty label sub-node.
    SwitchMissingVisibleLabel,
    /// `SliderMolecule` lacks a visible non-empty label sub-node.
    SliderMissingVisibleLabel,
    /// `SliderMolecule` lacks its anatomical track and steppers/notches sub-boxes.
    SliderMissingAnatomy,
}

/// Violation emitted when a switch or slider is rendered as an orphan box without label/anatomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OrphanControlViolation {
    /// Offending widget identifier.
    pub id: WidgetId,
    /// Accessible label key of the control.
    pub label: I18nKey,
    /// Specific orphan control defect.
    pub kind: OrphanControlKind,
}

/// Violation emitted when a full-row inspector control occupies `< 85%` of the inspector inner width.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InspectorWidthWasteViolation {
    /// Offending control widget identifier.
    pub id: WidgetId,
    /// Enclosing `TonalInspectorCard` identifier.
    pub card_id: WidgetId,
    /// Solved control width (`dp`).
    pub control_width: f32,
    /// Available inspector inner width (`dp`).
    pub inspector_inner_width: f32,
    /// Achieved occupation ratio (`control_width / inspector_inner_width`).
    pub occupation_ratio: f32,
}

/// Complete strict geometric audit report combining base X-Ray and the 5 structural honesty rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutAuditReport {
    /// Base `>= 56px` VR hit-target & pairwise collision audit.
    pub base: XRayAuditReport,
    /// Rule 1: nodes extending outside `0..window_width` or `0..window_height`.
    pub window_bounds_overflows: Vec<WindowBoundsOverflow>,
    /// Rule 2: translated text + paddings + icon exceeding available box width.
    pub text_truncations: Vec<TextTruncationViolation>,
    /// Rule 3: `NavRail` height `< 95%` or `StageViewport`/TUI `< 60%` width / `< 90%` height.
    pub shell_occupation_violations: Vec<ShellOccupationViolation>,
    /// Rule 4: `UnambiguousSwitch` / `SliderMolecule` missing visible label or slider anatomy.
    pub orphan_controls: Vec<OrphanControlViolation>,
    /// Rule 5: full-row inspector controls occupying `< 85%` of inspector inner width.
    pub inspector_width_waste: Vec<InspectorWidthWasteViolation>,
}

impl LayoutAuditReport {
    /// Returns the total count of violations across base X-Ray and all 5 strict rules.
    #[must_use]
    pub const fn total_violations(&self) -> usize {
        self.base.hit_target_violations.len()
            + self.base.collisions.len()
            + self.window_bounds_overflows.len()
            + self.text_truncations.len()
            + self.shell_occupation_violations.len()
            + self.orphan_controls.len()
            + self.inspector_width_waste.len()
    }

    /// Returns `true` only when every base and strict rule passes with zero violations.
    #[must_use]
    pub const fn is_strict_clean(&self) -> bool {
        self.total_violations() == 0
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::I18nKey;

    use super::{
        InspectorWidthWasteViolation, LayoutAuditReport, OrphanControlKind, OrphanControlViolation,
        ShellOccupationKind, ShellOccupationViolation, TextTruncationViolation,
        WindowBoundsOverflow,
    };
    use crate::roles::WidgetId;
    use crate::storybook::xray::{
        CollisionViolation, HitTargetViolation, SpacingGuides, XRayAuditReport,
    };

    fn sample_xray() -> XRayAuditReport {
        let hit = HitTargetViolation {
            id: WidgetId(1),
            label: I18nKey::AtomButtonRole,
            width: 40.0,
            height: 40.0,
            required_min: 56.0,
        };
        let col = CollisionViolation {
            first: WidgetId(1),
            second: WidgetId(2),
        };
        XRayAuditReport {
            control_count: 7,
            hit_target_violations: vec![hit, hit, hit],
            collisions: vec![col, col, col],
            spacing: SpacingGuides {
                friend_tight: 8.0,
                friend_group: 16.0,
                section_gap: 24.0,
                vr_min_hit: 56.0,
            },
        }
    }

    #[test]
    fn total_violations_sums_all_seven_categories() {
        let ovf = WindowBoundsOverflow {
            id: WidgetId(3),
            x: -1.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
            window_width: 1600.0,
            window_height: 1000.0,
        };
        let tr = TextTruncationViolation {
            id: WidgetId(4),
            label: I18nKey::AtomButtonRole,
            required_width: 200.0,
            available_width: 100.0,
        };
        let sh = ShellOccupationViolation {
            id: WidgetId(5),
            kind: ShellOccupationKind::NavRailHeight,
            actual: 300.0,
            required: 950.0,
        };
        let orp = OrphanControlViolation {
            id: WidgetId(6),
            label: I18nKey::AtomSwitchRole,
            kind: OrphanControlKind::SwitchMissingVisibleLabel,
        };
        let wst = InspectorWidthWasteViolation {
            id: WidgetId(7),
            card_id: WidgetId(8),
            control_width: 200.0,
            inspector_inner_width: 400.0,
            occupation_ratio: 0.5,
        };
        let rep = LayoutAuditReport {
            base: sample_xray(),
            window_bounds_overflows: vec![ovf, ovf, ovf],
            text_truncations: vec![tr, tr, tr],
            shell_occupation_violations: vec![sh, sh, sh],
            orphan_controls: vec![orp, orp, orp],
            inspector_width_waste: vec![wst, wst, wst],
        };
        assert_eq!(rep.total_violations(), 21);
        assert!(!rep.is_strict_clean());
    }
}
