//! Strict audit tests for Rule 1 (`WindowBoundsOverflow`).

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;
use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::storybook::{StrictAuditConfig, StrictAuditInput, audit_layout_strict};
use vstrem_ui_layout::{
    ControlBounds, LayoutNode, SolvedLayout, StackDirection, SurfaceBounds, SurfaceRole, WidgetId,
};

const fn ctrl(id: u64, r: [f32; 4]) -> ControlBounds {
    ControlBounds {
        id: WidgetId(id),
        x: r[0],
        y: r[1],
        width: r[2],
        height: r[3],
        min_hit_height: 56.0,
        label: I18nKey::AtomButtonRole,
        z_layer: vstrem_ui_layout::ZLayer::Chrome,
    }
}

const fn empty_container() -> LayoutNode {
    LayoutNode::Container {
        id: WidgetId(1),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children: vec![],
    }
}

fn overflow_fixture() -> SolvedLayout {
    SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: vec![
            ctrl(10, [-1.0, 10.0, 60.0, 60.0]),
            ctrl(11, [10.0, -1.0, 60.0, 60.0]),
            ctrl(12, [1550.0, 10.0, 60.0, 60.0]),
            ctrl(13, [10.0, 950.0, 60.0, 60.0]),
            ctrl(14, [-0.01, -0.01, 1600.02, 1000.02]),
            ctrl(15, [0.0, 0.0, 1600.01, 1000.01]),
        ],
        surfaces: vec![
            SurfaceBounds {
                id: WidgetId(20),
                surface: SurfaceRole::InspectorCard,
                x: 1500.0,
                y: 0.0,
                width: 200.0,
                height: 400.0,
                z_layer: vstrem_ui_layout::ZLayer::Chrome,
            },
            SurfaceBounds {
                id: WidgetId(21),
                surface: SurfaceRole::InspectorCard,
                x: 0.0,
                y: 0.0,
                width: 400.0,
                height: 400.0,
                z_layer: vstrem_ui_layout::ZLayer::Chrome,
            },
        ],
        anatomy: BTreeMap::new(),
    }
}

#[test]
fn detects_window_bounds_overflow_on_all_four_edges_and_surfaces()
-> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let root = empty_container();
    let solved = overflow_fixture();
    let report = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &solved,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "OK".to_owned(),
    );
    let ids: BTreeSet<WidgetId> = report
        .window_bounds_overflows
        .iter()
        .map(|v| v.id)
        .collect();
    assert_eq!(
        ids,
        BTreeSet::from([
            WidgetId(10),
            WidgetId(11),
            WidgetId(12),
            WidgetId(13),
            WidgetId(20),
        ])
    );
    assert!(!report.is_strict_clean());
    assert!(report.total_violations() >= 5);
    Ok(())
}

proptest! {
    #[test]
    fn window_bounds_never_flags_strictly_interior_controls(
        x in 0.0f32..1400.0,
        y in 0.0f32..800.0,
        w in 56.0f32..200.0,
        h in 56.0f32..200.0,
    ) {
        let Ok(dims) = M3eDimensions::embedded() else {
            return Err(TestCaseError::fail("embedded dims"));
        };
        let root = empty_container();
        let solved = SolvedLayout {
            root_size: (1600.0, 1000.0),
            controls: vec![ctrl(1, [x, y, w, h])],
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
        prop_assert!(rep.window_bounds_overflows.is_empty());
    }
}
