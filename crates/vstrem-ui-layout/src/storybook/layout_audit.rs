//! Strict geometric layout auditor (`audit_layout_strict`) enforcing 5 honesty invariants.

use std::collections::BTreeMap;

use vstrem_domain::I18nKey;
use vstrem_tokens::M3eDimensions;

use super::layout_audit_rules::{
    check_inspector_width_waste, check_orphan_controls, check_shell_occupation,
};
use super::layout_audit_text::check_text_truncation;
use super::layout_audit_types::{LayoutAuditReport, StrictAuditConfig, WindowBoundsOverflow};
use super::xray::audit_layout;
use crate::roles::{ControlBounds, WidgetId};
use crate::taffy_specs::SolvedLayout;
use crate::tree::LayoutNode;

const EPS: f32 = 0.01;

/// Bundled inputs for [`audit_layout_strict`] keeping the public API concise.
pub struct StrictAuditInput<'a> {
    /// Declarative layout tree to inspect for semantics and hierarchy.
    pub root: &'a LayoutNode,
    /// Solved `taffy` geometry and anatomy metadata.
    pub solved: &'a SolvedLayout,
    /// Tokenized M3E dimensions and typography scale.
    pub dims: &'a M3eDimensions,
    /// Target window canvas bounds (e.g. `1600x1000`).
    pub config: StrictAuditConfig,
}

fn check_rect_in_window(
    id: WidgetId,
    rect: [f32; 4],
    cfg: StrictAuditConfig,
) -> Option<WindowBoundsOverflow> {
    let [x, y, width, height] = rect;
    let out_left = x < -EPS;
    let out_top = y < -EPS;
    let out_right = x + width > cfg.window_width + EPS;
    let out_bottom = y + height > cfg.window_height + EPS;
    if out_left || out_top || out_right || out_bottom {
        Some(WindowBoundsOverflow {
            id,
            x,
            y,
            width,
            height,
            window_width: cfg.window_width,
            window_height: cfg.window_height,
        })
    } else {
        None
    }
}

fn check_window_bounds(solved: &SolvedLayout, cfg: StrictAuditConfig) -> Vec<WindowBoundsOverflow> {
    let mut out = Vec::new();
    for ctrl in &solved.controls {
        if let Some(v) =
            check_rect_in_window(ctrl.id, [ctrl.x, ctrl.y, ctrl.width, ctrl.height], cfg)
        {
            out.push(v);
        }
    }
    for surf in &solved.surfaces {
        if let Some(v) =
            check_rect_in_window(surf.id, [surf.x, surf.y, surf.width, surf.height], cfg)
        {
            out.push(v);
        }
    }
    out
}

/// Audits `input` against base `56px` X-Ray rules plus all 5 strict geometric honesty rules.
#[must_use]
pub fn audit_layout_strict(
    input: &StrictAuditInput<'_>,
    resolve_text: &dyn Fn(I18nKey) -> String,
) -> LayoutAuditReport {
    let base = audit_layout(input.solved, input.dims);
    let controls: BTreeMap<WidgetId, ControlBounds> =
        input.solved.controls.iter().map(|c| (c.id, *c)).collect();
    LayoutAuditReport {
        base,
        window_bounds_overflows: check_window_bounds(input.solved, input.config),
        text_truncations: check_text_truncation(input.root, &controls, input.dims, resolve_text),
        shell_occupation_violations: check_shell_occupation(input.root, &controls, input.config),
        orphan_controls: check_orphan_controls(input.root, input.solved, resolve_text),
        inspector_width_waste: check_inspector_width_waste(
            input.root,
            input.solved,
            &controls,
            input.dims,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roles::SurfaceRole;
    use crate::tree::StackDirection;

    #[test]
    fn empty_layout_passes_strict_audit() -> Result<(), vstrem_tokens::TokenError> {
        let dims = M3eDimensions::embedded()?;
        let root = LayoutNode::Container {
            id: WidgetId(1),
            direction: StackDirection::Row,
            surface: SurfaceRole::Canvas,
            children: vec![],
        };
        let solved = SolvedLayout {
            root_size: (1600.0, 1000.0),
            controls: vec![],
            surfaces: vec![],
            anatomy: BTreeMap::new(),
        };
        let rep = audit_layout_strict(
            &StrictAuditInput {
                root: &root,
                solved: &solved,
                dims: &dims,
                config: StrictAuditConfig::STANDARD_1600X1000,
            },
            &|_| "OK".to_owned(),
        );
        assert!(rep.is_strict_clean());
        Ok(())
    }
}
