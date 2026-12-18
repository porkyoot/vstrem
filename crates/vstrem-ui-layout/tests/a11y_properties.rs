//! Exhaustive WCAG 2.2 `accesskit` tree tests covering all `LayoutNode` variants.

mod common;

use accesskit::{Node, Role, Toggled};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::{
    AnchoredBadge, IconGlyph, InteractionState, KittyCompatibleTuiLogTerminal, LayoutNode,
    M3BadgeKind, MaterialIconNode, MaterialShape, MaterialSymbolSpec, ShapeCropDecorator,
    StackDirection, StageOverlayMode, StageViewportSlot, SurfaceRole, TuiLogFilterLevel, WidgetId,
    build_accesskit_tree,
};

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

    let extra = LayoutNode::Container {
        id: WidgetId(100),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::StageViewportSlot(StageViewportSlot {
                id: WidgetId(101),
                label: I18nKey::NavLive,
                aspect_ratio: 16.0 / 9.0,
                overlay_mode: StageOverlayMode::default(),
            }),
            LayoutNode::KittyCompatibleTuiLogTerminal(KittyCompatibleTuiLogTerminal {
                id: WidgetId(102),
                label: I18nKey::NavSystem,
                search_query: String::new(),
                filter_level: TuiLogFilterLevel::All,
                header_lines: Vec::new(),
                entries: Vec::new(),
                state: InteractionState::Resting,
            }),
            LayoutNode::AnchoredBadge(AnchoredBadge {
                id: WidgetId(103),
                icon: IconGlyph::Camera,
                label: I18nKey::StatusPipeWireLive,
                badge: Some(M3BadgeKind::SmallDot),
                selected: false,
                state: InteractionState::Resting,
            }),
            LayoutNode::ShapeCrop(ShapeCropDecorator {
                id: WidgetId(104),
                shape: MaterialShape::Circle,
                label: I18nKey::AtomThumbnailRole,
                state: InteractionState::Resting,
            }),
            LayoutNode::MaterialIcon(MaterialIconNode {
                id: WidgetId(105),
                spec: MaterialSymbolSpec::new("home"),
                label: I18nKey::AtomButtonRole,
                state: InteractionState::Resting,
            }),
        ],
    };
    let extra_tree = build_accesskit_tree(&extra, &|k| k.ftl_id().to_owned());
    assert_eq!(
        find_node(&extra_tree.nodes, 101).ok_or("stage")?.role(),
        Role::Region
    );
    assert_eq!(
        find_node(&extra_tree.nodes, 102).ok_or("tui")?.role(),
        Role::Log
    );
    assert_eq!(
        find_node(&extra_tree.nodes, 103).ok_or("badge2")?.role(),
        Role::Button
    );
    assert_eq!(
        find_node(&extra_tree.nodes, 104).ok_or("shape")?.role(),
        Role::Image
    );
    assert_eq!(
        find_node(&extra_tree.nodes, 105).ok_or("icon")?.role(),
        Role::Image
    );
    Ok(())
}
