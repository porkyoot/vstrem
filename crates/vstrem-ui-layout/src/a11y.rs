//! Pure WCAG 2.2 `accesskit` tree generator for every `LayoutNode`.

use accesskit::{Node, NodeId, Role, Toggled, TreeId, TreeInfo, TreeUpdate};
use vstrem_domain::I18nKey;

use super::molecules::SliderKind;
use super::roles::{InteractionState, WidgetId};
use super::tree::LayoutNode;

const fn to_node_id(id: WidgetId) -> NodeId {
    NodeId(id.0)
}

fn apply_common_state(node: &mut Node, state: InteractionState) {
    if state.is_disabled() {
        node.set_disabled();
    }
    if state.is_selected() {
        node.set_selected(true);
    }
}

/// Builds a complete `accesskit::TreeUpdate` from a [`LayoutNode`] and a label resolver.
pub fn build_accesskit_tree<F>(root: &LayoutNode, resolve_label: &F) -> TreeUpdate
where
    F: Fn(I18nKey) -> String,
{
    let mut nodes: Vec<(NodeId, Node)> = Vec::new();
    let root_id = collect_node(root, resolve_label, &mut nodes);
    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(root_id)),
        tree_id: TreeId::ROOT,
        focus: root_id,
    }
}

fn make_labeled(role: Role, label: String, state: InteractionState) -> Node {
    let mut acc = Node::new(role);
    acc.set_label(label);
    apply_common_state(&mut acc, state);
    acc
}

fn build_atom_a11y<F>(node: &LayoutNode, resolve: &F) -> Option<(WidgetId, Node)>
where
    F: Fn(I18nKey) -> String,
{
    match node {
        LayoutNode::DecoratorButton(b) => {
            Some((b.id, make_labeled(Role::Button, resolve(b.label), b.state)))
        }
        LayoutNode::IconButton(b) => {
            Some((b.id, make_labeled(Role::Button, resolve(b.label), b.state)))
        }
        LayoutNode::UnambiguousSwitch(s) => {
            let mut acc = make_labeled(Role::Switch, resolve(s.label), s.state);
            acc.set_toggled(if s.checked {
                Toggled::True
            } else {
                Toggled::False
            });
            Some((s.id, acc))
        }
        LayoutNode::ComparatorButton(c) => Some((
            c.id,
            make_labeled(Role::Button, resolve(c.accessible_label()), c.state),
        )),
        LayoutNode::RoundedMediaThumbnail(t) => {
            Some((t.id, make_labeled(Role::Image, resolve(t.label), t.state)))
        }
        LayoutNode::TelemetryBadge(b) => {
            let mut acc = make_labeled(Role::Status, resolve(b.label), InteractionState::Resting);
            acc.set_value(b.value_text.clone());
            Some((b.id, acc))
        }
        _ => None,
    }
}

fn build_molecule_a11y<F>(node: &LayoutNode, resolve: &F) -> Option<(WidgetId, Node)>
where
    F: Fn(I18nKey) -> String,
{
    match node {
        LayoutNode::Slider(s) => {
            let mut acc = make_labeled(Role::Slider, resolve(s.label), s.state);
            acc.set_min_numeric_value(0.0);
            acc.set_max_numeric_value(1.0);
            let val = match &s.kind {
                SliderKind::VrStepperHorizontal { value }
                | SliderKind::VrStepperVertical { value } => f64::from(value.get()),
                SliderKind::DiscreteNotchedIcon {
                    selected_index,
                    notches,
                } => {
                    let sel = f64::from(u16::try_from(*selected_index).unwrap_or(u16::MAX));
                    let max_idx = f64::from(
                        u16::try_from(notches.len().saturating_sub(1).max(1)).unwrap_or(1),
                    );
                    sel / max_idx
                }
                SliderKind::GhostThresholdComparator { rule, .. } => {
                    f64::from(rule.threshold.get())
                }
            };
            acc.set_numeric_value(val);
            Some((s.id, acc))
        }
        LayoutNode::SegmentedGroup(g) => Some((
            g.id,
            make_labeled(Role::TabList, resolve(g.role_label), g.state),
        )),
        LayoutNode::ExpressionDetectEditTile(t) => {
            let mut acc = make_labeled(Role::Button, resolve(t.label), InteractionState::Resting);
            acc.set_selected(t.is_edit_target);
            Some((t.id, acc))
        }
        LayoutNode::StagingCommitBar(b) => Some((
            b.id,
            make_labeled(
                Role::Toolbar,
                resolve(I18nKey::StagingCommitToLive),
                b.state,
            ),
        )),
        _ => None,
    }
}

fn build_organism_a11y<F>(node: &LayoutNode, resolve: &F) -> Option<(WidgetId, Node)>
where
    F: Fn(I18nKey) -> String,
{
    match node {
        LayoutNode::StudioNavRail(r) => Some((
            r.id,
            make_labeled(
                Role::Navigation,
                resolve(I18nKey::NavLive),
                InteractionState::Resting,
            ),
        )),
        LayoutNode::FloatingToolbar(tb) => Some((
            tb.id,
            make_labeled(Role::Toolbar, resolve(tb.label), InteractionState::Resting),
        )),
        LayoutNode::LivePiPMonitorFrame(p) => Some((
            p.id,
            make_labeled(
                Role::Region,
                resolve(I18nKey::PipLiveBadge),
                InteractionState::Resting,
            ),
        )),
        LayoutNode::OrbitalDirectionSphere(o) => {
            Some((o.id, make_labeled(Role::Slider, resolve(o.label), o.state)))
        }
        LayoutNode::CielabRadialColorPicker(p) => Some((
            p.id,
            make_labeled(
                Role::ColorWell,
                resolve(I18nKey::ColorPickerChromaticDisc),
                p.state,
            ),
        )),
        LayoutNode::SpringSpeedCurveEditor(c) => {
            Some((c.id, make_labeled(Role::Canvas, resolve(c.label), c.state)))
        }
        _ => None,
    }
}

fn collect_node<F>(node: &LayoutNode, resolve: &F, out: &mut Vec<(NodeId, Node)>) -> NodeId
where
    F: Fn(I18nKey) -> String,
{
    match node {
        LayoutNode::Container { id, children, .. } => {
            let child_ids: Vec<NodeId> = children
                .iter()
                .map(|c| collect_node(c, resolve, out))
                .collect();
            let mut acc = Node::new(Role::GenericContainer);
            acc.set_children(child_ids);
            let nid = to_node_id(*id);
            out.push((nid, acc));
            nid
        }
        LayoutNode::TonalInspectorCard(card) => {
            let child_ids: Vec<NodeId> = card
                .children
                .iter()
                .map(|c| collect_node(c, resolve, out))
                .collect();
            let mut acc = Node::new(Role::Region);
            acc.set_label(resolve(card.title));
            acc.set_children(child_ids);
            let nid = to_node_id(card.id);
            out.push((nid, acc));
            nid
        }
        _ => {
            let (id, acc) = build_atom_a11y(node, resolve)
                .or_else(|| build_molecule_a11y(node, resolve))
                .or_else(|| build_organism_a11y(node, resolve))
                .unwrap_or_else(|| (WidgetId(0), Node::new(Role::GenericContainer)));
            let nid = to_node_id(id);
            out.push((nid, acc));
            nid
        }
    }
}

#[cfg(test)]
mod tests {
    use accesskit::Role;
    use vstrem_domain::I18nKey;

    use super::super::atoms::IconButton;
    use super::super::roles::IconGlyph;
    use super::{InteractionState, LayoutNode, WidgetId, build_accesskit_tree};

    #[test]
    fn builds_accessible_icon_button_node() {
        let node = LayoutNode::IconButton(IconButton {
            id: WidgetId(7),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: InteractionState::Disabled,
        });
        let update = build_accesskit_tree(&node, &|k| k.ftl_id().to_owned());
        assert_eq!(update.nodes.len(), 1);
        assert_eq!(update.nodes[0].1.role(), Role::Button);
        assert!(update.nodes[0].1.is_disabled());
    }
}
