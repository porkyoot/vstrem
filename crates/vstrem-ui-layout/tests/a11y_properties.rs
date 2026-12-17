//! Exhaustive WCAG 2.2 `accesskit` tree tests covering all `LayoutNode` variants.

mod common;

use accesskit::{Node, Role, Toggled};
use vstrem_ui_layout::build_accesskit_tree;

use common::{SampleConfig, sample_tree};

fn find_node(nodes: &[(accesskit::NodeId, Node)], id: u64) -> Option<&Node> {
    nodes.iter().find(|(nid, _)| nid.0 == id).map(|(_, n)| n)
}

const fn expected_a11y_roles() -> [(u64, Role); 18] {
    [
        (50, Role::Region),
        (2, Role::Button),
        (3, Role::Switch),
        (4, Role::Button),
        (5, Role::Image),
        (7, Role::Status),
        (8, Role::Slider),
        (10, Role::Slider),
        (11, Role::Slider),
        (12, Role::TabList),
        (13, Role::Button),
        (14, Role::Toolbar),
        (15, Role::Navigation),
        (16, Role::Toolbar),
        (18, Role::Region),
        (19, Role::Slider),
        (20, Role::ColorWell),
        (21, Role::Canvas),
    ]
}

#[test]
fn accesskit_tree_maps_every_atom_molecule_and_organism() -> Result<(), Box<dyn std::error::Error>>
{
    let root = sample_tree(SampleConfig {
        compact: false,
        horizontal_tb: true,
    });
    let tree = build_accesskit_tree(&root, &|k| k.ftl_id().to_owned());
    for (id, role) in expected_a11y_roles() {
        assert_eq!(
            find_node(&tree.nodes, id).ok_or("missing node")?.role(),
            role
        );
    }
    assert_eq!(
        find_node(&tree.nodes, 3).ok_or("sw")?.toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        find_node(&tree.nodes, 10).ok_or("notch")?.numeric_value(),
        Some(0.5)
    );
    assert_eq!(
        find_node(&tree.nodes, 11).ok_or("ghost")?.numeric_value(),
        Some(0.75)
    );
    assert_eq!(
        find_node(&tree.nodes, 13).ok_or("tile")?.is_selected(),
        Some(true)
    );
    assert_eq!(
        find_node(&tree.nodes, 7).ok_or("badge")?.value(),
        Some("120 FPS")
    );
    Ok(())
}
