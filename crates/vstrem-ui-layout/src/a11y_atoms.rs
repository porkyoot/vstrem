//! Atom accessibility node builders (`accesskit`) for [`crate::a11y`].

use accesskit::{Action, Node, Role, Toggled};
use vstrem_i18n::I18nKey;

use super::roles::{InteractionState, WidgetId};
use super::tree::LayoutNode;

pub fn make_labeled(role: Role, label: String, state: InteractionState) -> Node {
    let mut acc = Node::new(role);
    acc.set_label(label);
    if state.is_disabled() {
        acc.set_disabled();
    }
    if state.is_selected() {
        acc.set_selected(true);
    }
    acc
}

pub fn make_clickable(role: Role, label: String, state: InteractionState) -> Node {
    let mut acc = make_labeled(role, label, state);
    if !state.is_disabled() {
        acc.add_action(Action::Click);
    }
    acc
}

fn build_atom_controls_a11y<F>(node: &LayoutNode, resolve: &F) -> Option<(WidgetId, Node)>
where
    F: Fn(I18nKey) -> String,
{
    match node {
        LayoutNode::DecoratorButton(b) => Some((
            b.id,
            make_clickable(Role::Button, resolve(b.label), b.state),
        )),
        LayoutNode::IconButton(b) => Some((
            b.id,
            make_clickable(Role::Button, resolve(b.label), b.state),
        )),
        LayoutNode::UnambiguousSwitch(s) => {
            let mut acc = make_clickable(Role::Switch, resolve(s.label), s.state);
            acc.set_toggled(if s.checked {
                Toggled::True
            } else {
                Toggled::False
            });
            Some((s.id, acc))
        }
        LayoutNode::ComparatorButton(c) => Some((
            c.id,
            make_clickable(Role::Button, resolve(c.accessible_label()), c.state),
        )),
        LayoutNode::MaterialChip(c) => {
            let mut acc = make_clickable(Role::Button, resolve(c.label), c.state);
            acc.set_selected(c.selected);
            Some((c.id, acc))
        }
        _ => None,
    }
}

/// Builds an `accesskit::Node` for any atomic [`LayoutNode`].
pub fn build_atom_a11y<F>(node: &LayoutNode, resolve: &F) -> Option<(WidgetId, Node)>
where
    F: Fn(I18nKey) -> String,
{
    build_atom_controls_a11y(node, resolve).or_else(|| match node {
        LayoutNode::RoundedMediaThumbnail(t) => {
            Some((t.id, make_labeled(Role::Image, resolve(t.label), t.state)))
        }
        LayoutNode::TelemetryBadge(b) => {
            let mut acc = make_labeled(Role::Status, resolve(b.label), InteractionState::Resting);
            acc.set_value(b.value_text.clone());
            Some((b.id, acc))
        }
        LayoutNode::AnchoredBadge(b) => {
            Some((b.id, make_labeled(Role::Button, resolve(b.label), b.state)))
        }
        LayoutNode::ShapeCrop(s) => {
            Some((s.id, make_labeled(Role::Image, resolve(s.label), s.state)))
        }
        LayoutNode::MaterialIcon(m) => {
            Some((m.id, make_labeled(Role::Image, resolve(m.label), m.state)))
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use accesskit::Role;
    use vstrem_i18n::I18nKey;

    use super::build_atom_a11y;
    use crate::atoms::{M3ChipKind, MaterialChip};
    use crate::roles::{InteractionState, WidgetId};
    use crate::tree::LayoutNode;

    #[test]
    fn builds_selected_material_chip_a11y_node() {
        let chip = LayoutNode::MaterialChip(MaterialChip {
            id: WidgetId(9),
            label: I18nKey::NavLive,
            icon: None,
            kind: M3ChipKind::Filter,
            selected: true,
            state: InteractionState::Resting,
        });
        let built = build_atom_a11y(&chip, &|k| k.ftl_id().to_owned());
        assert!(built.is_some_and(|(id, n)| id == WidgetId(9) && n.role() == Role::Button));
    }
}
