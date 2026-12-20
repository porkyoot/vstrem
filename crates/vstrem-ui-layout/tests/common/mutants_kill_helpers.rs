//! Shared layout/a11y lookup helpers for `mutants_kill_audit` tests.

use vstrem_domain::{AppState, RailShellState};
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::templates::StudioViewProps;
use vstrem_ui_layout::{KittyCompatibleTuiLogTerminal, LayoutNode, WidgetId};

/// Builds default [`StudioViewProps`] using embedded palettes and dimensions.
#[must_use]
pub fn default_props() -> StudioViewProps {
    let palettes = PaletteTokens::embedded().ok();
    let dims = M3eDimensions::embedded().ok();
    match (palettes, dims) {
        (Some(p), Some(d)) => StudioViewProps::default_with_tokens(&p, &d),
        _ => StudioViewProps::from_app_state(
            &AppState::default(),
            &AppState::default(),
            &RailShellState::default(),
            0,
        ),
    }
}

const fn atom_id(node: &LayoutNode) -> Option<WidgetId> {
    match node {
        LayoutNode::MaterialChip(n) => Some(n.id),
        LayoutNode::DecoratorButton(n) => Some(n.id),
        LayoutNode::IconButton(n) => Some(n.id),
        LayoutNode::RoundedMediaThumbnail(n) => Some(n.id),
        LayoutNode::TelemetryBadge(n) => Some(n.id),
        _ => None,
    }
}

fn node_id(node: &LayoutNode) -> Option<WidgetId> {
    atom_id(node).or(match node {
        LayoutNode::Slider(n) => Some(n.id),
        LayoutNode::ExpressionDetectEditTile(n) => Some(n.id),
        LayoutNode::FloatingToolbar(n) => Some(n.id),
        LayoutNode::KittyCompatibleTuiLogTerminal(n) => Some(n.id),
        LayoutNode::TonalInspectorCard(n) => Some(n.id),
        LayoutNode::Container { id, .. } | LayoutNode::Box { id, .. } => Some(*id),
        _ => None,
    })
}

/// Recursively finds a [`LayoutNode`] by [`WidgetId`].
#[must_use]
pub fn find_layout(root: &LayoutNode, target: u64) -> Option<&LayoutNode> {
    if node_id(root) == Some(WidgetId(target)) {
        return Some(root);
    }
    match root {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_layout(c, target))
        }
        LayoutNode::TonalInspectorCard(card) => {
            card.children.iter().find_map(|c| find_layout(c, target))
        }
        _ => None,
    }
}

/// Recursively finds the first [`KittyCompatibleTuiLogTerminal`] node.
#[must_use]
pub fn find_tui(root: &LayoutNode) -> Option<&KittyCompatibleTuiLogTerminal> {
    match root {
        LayoutNode::KittyCompatibleTuiLogTerminal(t) => Some(t),
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(find_tui)
        }
        LayoutNode::TonalInspectorCard(card) => card.children.iter().find_map(find_tui),
        _ => None,
    }
}

/// Finds an `accesskit::Node` by numeric widget identifier.
#[must_use]
pub fn find_a11y(
    nodes: &[(accesskit::NodeId, accesskit::Node)],
    id: u64,
) -> Option<&accesskit::Node> {
    nodes
        .iter()
        .find(|(nid, _)| *nid == accesskit::NodeId(id))
        .map(|(_, n)| n)
}
