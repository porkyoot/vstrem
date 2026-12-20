//! Pure geometric X-Ray Layout auditor enforcing `>= 56px` VR hit targets and zero collisions.

use serde::{Deserialize, Serialize};
use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;

use crate::roles::WidgetId;
use crate::taffy_specs::SolvedLayout;

/// Geometric violation when an interactive control falls below its minimum VR hit-target size.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HitTargetViolation {
    /// Offending widget identifier.
    pub id: WidgetId,
    /// Accessible label key of the offending widget.
    pub label: I18nKey,
    /// Solved width in logical `dp`.
    pub width: f32,
    /// Solved height in logical `dp`.
    pub height: f32,
    /// Required minimum hit-target dimension (`>= 56px`, or `64px` for `FloatingToolbar`).
    pub required_min: f32,
}

/// Pairwise bounding-box overlap violation between two interactive controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CollisionViolation {
    /// First overlapping widget.
    pub first: WidgetId,
    /// Second overlapping widget.
    pub second: WidgetId,
}

/// Tokenized `8/16/24px` spacing guide metrics surfaced by X-Ray Layout mode.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpacingGuides {
    /// Related label + control gap (`8px`).
    pub friend_tight: f32,
    /// Intra-card sibling control gap (`16px`).
    pub friend_group: f32,
    /// Inter-card and HUD safe margin (`24px`).
    pub section_gap: f32,
    /// Mandatory VR minimum hit target (`56px`).
    pub vr_min_hit: f32,
}

/// Complete geometric X-Ray audit report for a [`SolvedLayout`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct XRayAuditReport {
    /// Total number of audited interactive controls.
    pub control_count: usize,
    /// Controls whose width or height is below `max(56px, control.min_hit_height)`.
    pub hit_target_violations: Vec<HitTargetViolation>,
    /// Pairs of interactive controls whose bounding rectangles overlap.
    pub collisions: Vec<CollisionViolation>,
    /// Tokenized spacing guides (`8 / 16 / 24px`) for visual X-Ray overlay rendering.
    pub spacing: SpacingGuides,
}

impl XRayAuditReport {
    /// Returns `true` when zero hit-target violations and zero collisions were detected.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.hit_target_violations.is_empty() && self.collisions.is_empty()
    }

    /// Returns `true` if `id` is flagged with a hit-target violation (drawn in Solarized Red).
    #[must_use]
    pub fn is_hit_violation(&self, id: WidgetId) -> bool {
        self.hit_target_violations.iter().any(|v| v.id == id)
    }

    /// Returns `true` if `id` participates in any bounding-box collision.
    #[must_use]
    pub fn is_colliding(&self, id: WidgetId) -> bool {
        self.collisions
            .iter()
            .any(|c| c.first == id || c.second == id)
    }
}

/// Audits a [`SolvedLayout`] against [`M3eDimensions`] for `>= 56px` VR hit targets and collisions.
#[must_use]
pub fn audit_layout(solved: &SolvedLayout, dims: &M3eDimensions) -> XRayAuditReport {
    const EPS: f32 = 0.01;
    let vr_min = dims.split_stage.vr_min_hit_target;
    let mut hit_target_violations = Vec::new();
    let mut collisions = Vec::new();

    for (idx, ctrl) in solved.controls.iter().enumerate() {
        let required_min = ctrl.min_hit_height.max(vr_min);
        if ctrl.width + EPS < required_min || ctrl.height + EPS < required_min {
            hit_target_violations.push(HitTargetViolation {
                id: ctrl.id,
                label: ctrl.label,
                width: ctrl.width,
                height: ctrl.height,
                required_min,
            });
        }
        for other in &solved.controls[idx + 1..] {
            if ctrl.z_layer == other.z_layer && ctrl.overlaps(other) {
                collisions.push(CollisionViolation {
                    first: ctrl.id,
                    second: other.id,
                });
            }
        }
    }

    XRayAuditReport {
        control_count: solved.controls.len(),
        hit_target_violations,
        collisions,
        spacing: SpacingGuides {
            friend_tight: dims.spacing.friend_tight,
            friend_group: dims.spacing.friend_group,
            section_gap: dims.spacing.section_gap,
            vr_min_hit: vr_min,
        },
    }
}

#[cfg(test)]
mod tests {
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::M3eDimensions;

    use super::{CollisionViolation, audit_layout};
    use crate::roles::{ControlBounds, WidgetId};
    use crate::taffy_specs::SolvedLayout;

    fn make_ctrl(id: u64, rect: [f32; 4], min_h: f32) -> ControlBounds {
        ControlBounds {
            id: WidgetId(id),
            x: rect[0],
            y: rect[1],
            width: rect[2],
            height: rect[3],
            min_hit_height: min_h,
            label: I18nKey::AtomButtonRole,
            z_layer: crate::z_layer::ZLayer::Chrome,
        }
    }

    fn make_solved(controls: Vec<ControlBounds>) -> SolvedLayout {
        SolvedLayout {
            root_size: (400.0, 200.0),
            controls,
            surfaces: vec![],
            anatomy: std::collections::BTreeMap::new(),
        }
    }

    #[test]
    fn clean_layout_passes_and_detects_sub_56px_and_collisions()
    -> Result<(), vstrem_tokens::TokenError> {
        let dims = M3eDimensions::embedded()?;
        let clean = make_solved(vec![
            make_ctrl(1, [0.0, 0.0, 55.99, 55.99], 56.0),
            make_ctrl(2, [72.0, 0.0, 64.0, 64.0], 64.0),
        ]);
        let report = audit_layout(&clean, &dims);
        assert!(report.is_clean());
        assert_eq!(report.control_count, 2);
        assert!((report.spacing.friend_tight - 8.0).abs() < f32::EPSILON);
        assert!((report.spacing.friend_group - 16.0).abs() < f32::EPSILON);
        assert!((report.spacing.section_gap - 24.0).abs() < f32::EPSILON);
        assert!((report.spacing.vr_min_hit - 56.0).abs() < f32::EPSILON);
        assert!(!report.is_hit_violation(WidgetId(1)));
        assert!(!report.is_colliding(WidgetId(1)));
        Ok(())
    }

    #[test]
    fn detects_isolated_and_combined_hit_target_and_collision_violations()
    -> Result<(), vstrem_tokens::TokenError> {
        let dims = M3eDimensions::embedded()?;
        let hit_only = audit_layout(
            &make_solved(vec![
                make_ctrl(20, [0.0, 0.0, 48.0, 56.0], 56.0),
                make_ctrl(21, [100.0, 0.0, 56.0, 56.0], 56.0),
            ]),
            &dims,
        );
        assert!(!hit_only.is_clean());
        assert!(hit_only.is_hit_violation(WidgetId(20)));
        assert!(!hit_only.is_hit_violation(WidgetId(21)));

        let collision_only = audit_layout(
            &make_solved(vec![
                make_ctrl(30, [0.0, 0.0, 56.0, 56.0], 56.0),
                make_ctrl(31, [20.0, 0.0, 56.0, 56.0], 56.0),
            ]),
            &dims,
        );
        assert!(!collision_only.is_clean());
        assert!(collision_only.is_colliding(WidgetId(30)));
        Ok(())
    }

    #[test]
    fn detects_combined_sub_56px_and_collision_violations() -> Result<(), vstrem_tokens::TokenError>
    {
        let dims = M3eDimensions::embedded()?;
        let broken = SolvedLayout {
            root_size: (400.0, 200.0),
            controls: vec![
                make_ctrl(10, [0.0, 0.0, 48.0, 56.0], 56.0),
                make_ctrl(11, [20.0, 0.0, 56.0, 40.0], 56.0),
                make_ctrl(12, [200.0, 0.0, 64.0, 60.0], 64.0),
            ],
            surfaces: vec![],
            anatomy: std::collections::BTreeMap::new(),
        };
        let bad = audit_layout(&broken, &dims);
        assert!(!bad.is_clean());
        assert_eq!(bad.hit_target_violations.len(), 3);
        assert!(bad.is_hit_violation(WidgetId(10)));
        assert!(bad.is_hit_violation(WidgetId(11)));
        assert!(bad.is_hit_violation(WidgetId(12)));
        assert_eq!(
            bad.collisions,
            vec![CollisionViolation {
                first: WidgetId(10),
                second: WidgetId(11),
            }]
        );
        assert!(bad.is_colliding(WidgetId(10)));
        assert!(bad.is_colliding(WidgetId(11)));
        assert!(!bad.is_colliding(WidgetId(12)));

        let mut z0 = make_ctrl(40, [0.0, 0.0, 800.0, 600.0], 56.0);
        z0.z_layer = crate::z_layer::ZLayer::StageBackground;
        let z1 = make_ctrl(41, [24.0, 24.0, 200.0, 56.0], 56.0);
        assert!(audit_layout(&make_solved(vec![z0, z1]), &dims).is_clean());
        Ok(())
    }
}
