//! Strict geometric audit rules 3, 4, and 5 (shell occupation, orphan controls, inspector width waste).

use std::collections::BTreeMap;

use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;

use super::layout_audit_text::walk_nodes;
use super::layout_audit_types::{
    AnatomyPart, InspectorWidthWasteViolation, OrphanControlKind, OrphanControlViolation,
    ShellOccupationKind, ShellOccupationViolation, StrictAuditConfig,
};
use crate::molecules::{SliderKind, SliderMolecule};
use crate::organisms::CielabPickerVariant;
use crate::roles::{ControlBounds, WidgetId};
use crate::taffy_specs::SolvedLayout;
use crate::tree::{LayoutNode, StackDirection};

const EPS: f32 = 0.01;
const NAV_RAIL_MIN_HEIGHT_RATIO: f32 = 0.95;
const STAGE_MIN_WIDTH_RATIO: f32 = 0.60;
const STAGE_MIN_HEIGHT_RATIO: f32 = 0.90;
const INSPECTOR_MIN_WIDTH_RATIO: f32 = 0.85;

pub fn check_shell_occupation(
    root: &LayoutNode,
    controls: &BTreeMap<WidgetId, ControlBounds>,
    cfg: StrictAuditConfig,
) -> Vec<ShellOccupationViolation> {
    let (mut nav_id, mut stage_id) = (None, None);
    walk_nodes(root, &mut |node| match node {
        LayoutNode::StudioNavRail(r) => nav_id = Some(r.id),
        LayoutNode::StageViewportSlot(s) => stage_id = Some(s.id),
        LayoutNode::KittyCompatibleTuiLogTerminal(t) => stage_id = Some(t.id),
        _ => {}
    });
    let mut out = Vec::new();
    let Some(nav) = nav_id.and_then(|nid| controls.get(&nid)) else {
        return out;
    };
    let req_h = cfg.window_height * NAV_RAIL_MIN_HEIGHT_RATIO;
    if nav.height + EPS < req_h {
        out.push(ShellOccupationViolation {
            id: nav.id,
            kind: ShellOccupationKind::NavRailHeight,
            actual: nav.height,
            required: req_h,
        });
    }
    if let Some(stage) = stage_id.and_then(|sid| controls.get(&sid)) {
        let stage_min_w = cfg.window_width * STAGE_MIN_WIDTH_RATIO;
        let stage_min_h = cfg.window_height * STAGE_MIN_HEIGHT_RATIO;
        if stage.width + EPS < stage_min_w {
            out.push(ShellOccupationViolation {
                id: stage.id,
                kind: ShellOccupationKind::StageWidth,
                actual: stage.width,
                required: stage_min_w,
            });
        }
        if stage.height + EPS < stage_min_h {
            out.push(ShellOccupationViolation {
                id: stage.id,
                kind: ShellOccupationKind::StageHeight,
                actual: stage.height,
                required: stage_min_h,
            });
        }
    }
    out
}

fn check_slider_orphan(
    sl: &SliderMolecule,
    solved: &SolvedLayout,
    resolve_text: &dyn Fn(I18nKey) -> String,
    out: &mut Vec<OrphanControlViolation>,
) {
    let parts = solved.anatomy.get(&sl.id);
    let has_label = parts.is_some_and(|p| p.contains(&AnatomyPart::VisibleLabel));
    if !has_label || resolve_text(sl.label).trim().is_empty() {
        out.push(OrphanControlViolation {
            id: sl.id,
            label: sl.label,
            kind: OrphanControlKind::SliderMissingVisibleLabel,
        });
    }
    let secondary = match sl.kind {
        SliderKind::DiscreteNotchedIcon { .. } => AnatomyPart::SliderNotches,
        _ => AnatomyPart::SliderSteppers,
    };
    let has_anatomy =
        parts.is_some_and(|p| p.contains(&AnatomyPart::SliderTrack) && p.contains(&secondary));
    if !has_anatomy {
        out.push(OrphanControlViolation {
            id: sl.id,
            label: sl.label,
            kind: OrphanControlKind::SliderMissingAnatomy,
        });
    }
}

pub fn check_orphan_controls(
    root: &LayoutNode,
    solved: &SolvedLayout,
    resolve_text: &dyn Fn(I18nKey) -> String,
) -> Vec<OrphanControlViolation> {
    let mut out = Vec::new();
    walk_nodes(root, &mut |node| match node {
        LayoutNode::UnambiguousSwitch(sw) => {
            let has_part = solved
                .anatomy
                .get(&sw.id)
                .is_some_and(|p| p.contains(&AnatomyPart::VisibleLabel));
            if !has_part || resolve_text(sw.label).trim().is_empty() {
                out.push(OrphanControlViolation {
                    id: sw.id,
                    label: sw.label,
                    kind: OrphanControlKind::SwitchMissingVisibleLabel,
                });
            }
        }
        LayoutNode::Slider(sl) => check_slider_orphan(sl, solved, resolve_text, &mut out),
        _ => {}
    });
    out
}

const fn full_row_leaf_id(node: &LayoutNode) -> Option<WidgetId> {
    match node {
        LayoutNode::Slider(s) => Some(s.id),
        LayoutNode::DecoratorButton(b) => Some(b.id),
        LayoutNode::UnambiguousSwitch(s) => Some(s.id),
        LayoutNode::SegmentedGroup(g) => Some(g.id),
        LayoutNode::TelemetryBadge(b) => Some(b.id),
        LayoutNode::SpringSpeedCurveEditor(c) => Some(c.id),
        LayoutNode::CielabRadialColorPicker(p)
            if matches!(p.variant, CielabPickerVariant::Full) =>
        {
            Some(p.id)
        }
        _ => None,
    }
}

fn collect_full_row_ids(children: &[LayoutNode], ids: &mut Vec<WidgetId>) {
    for child in children {
        if let Some(id) = full_row_leaf_id(child) {
            ids.push(id);
            continue;
        }
        match child {
            LayoutNode::Container {
                direction: StackDirection::Column,
                children: nested,
                ..
            }
            | LayoutNode::Box {
                direction: StackDirection::Column,
                children: nested,
                ..
            } => collect_full_row_ids(nested, ids),
            LayoutNode::Container {
                direction: StackDirection::Row,
                children: nested,
                ..
            }
            | LayoutNode::Box {
                direction: StackDirection::Row,
                children: nested,
                ..
            } if nested.len() == 1 => collect_full_row_ids(nested, ids),
            _ => {}
        }
    }
}

pub fn check_inspector_width_waste(
    root: &LayoutNode,
    solved: &SolvedLayout,
    controls: &BTreeMap<WidgetId, ControlBounds>,
    dims: &M3eDimensions,
) -> Vec<InspectorWidthWasteViolation> {
    let mut out = Vec::new();
    let pad_h = dims.spacing.friend_group * 2.0;
    walk_nodes(root, &mut |node| {
        let LayoutNode::TonalInspectorCard(card) = node else {
            return;
        };
        let Some(surf) = solved.surfaces.iter().find(|s| s.id == card.id) else {
            return;
        };
        let inner_w = (surf.width - pad_h).max(1.0);
        let mut row_ids = Vec::new();
        collect_full_row_ids(&card.children, &mut row_ids);
        for id in row_ids {
            if let Some(ctrl) = controls.get(&id) {
                let ratio = ctrl.width / inner_w;
                if ratio + EPS < INSPECTOR_MIN_WIDTH_RATIO {
                    out.push(InspectorWidthWasteViolation {
                        id,
                        card_id: card.id,
                        control_width: ctrl.width,
                        inspector_inner_width: inner_w,
                        occupation_ratio: ratio,
                    });
                }
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{StrictAuditConfig, check_shell_occupation};
    use crate::roles::{SurfaceRole, WidgetId};
    use crate::tree::{LayoutNode, StackDirection};

    #[test]
    fn non_shell_container_has_zero_shell_violations() {
        let node = LayoutNode::Container {
            id: WidgetId(1),
            direction: StackDirection::Row,
            surface: SurfaceRole::Canvas,
            children: vec![],
        };
        let res = check_shell_occupation(
            &node,
            &BTreeMap::new(),
            StrictAuditConfig::STANDARD_1600X1000,
        );
        assert_eq!(res.len(), 0);
    }
}
