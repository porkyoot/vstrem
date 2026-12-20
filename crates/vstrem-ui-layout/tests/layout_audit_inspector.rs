//! Strict audit tests for Rule 5 (`InspectorWidthWasteViolation`) across all full-row widget types.

use std::collections::{BTreeMap, BTreeSet};

use vstrem_domain::UnitFloat;
use vstrem_i18n::I18nKey;
use vstrem_tokens::{LabColor, M3eDimensions, SpringSpec};
use vstrem_ui_layout::storybook::{StrictAuditConfig, StrictAuditInput, audit_layout_strict};
use vstrem_ui_layout::{
    BoxLayout, CielabRadialColorPicker, ControlBounds, DecoratorButton, DecoratorButtonVariant,
    IconGlyph, InteractionState, LayoutNode, SegmentedGroupKind, SegmentedGroupMolecule,
    SegmentedItem, SegmentedSeparator, SliderKind, SliderMolecule, SolvedLayout,
    SpringSpeedCurveEditor, StackDirection, SurfaceBounds, SurfaceRole, TelemetryBadge,
    TonalInspectorCard, UnambiguousSwitch, WidgetId,
};

const fn ctrl(id: u64, x: f32, y: f32, w: f32) -> ControlBounds {
    ControlBounds {
        id: WidgetId(id),
        x,
        y,
        width: w,
        height: 56.0,
        min_hit_height: 56.0,
        label: I18nKey::AtomButtonRole,
        z_layer: vstrem_ui_layout::ZLayer::Chrome,
    }
}

fn column_controls_part_a() -> Vec<LayoutNode> {
    vec![
        LayoutNode::Box {
            id: WidgetId(510),
            direction: StackDirection::Row,
            surface: SurfaceRole::Canvas,
            layout: BoxLayout::default(),
            children: vec![LayoutNode::Slider(SliderMolecule::new(
                WidgetId(511),
                I18nKey::SliderValueRole,
                SliderKind::VrStepperHorizontal {
                    value: UnitFloat::clamped(0.5),
                },
            ))],
        },
        LayoutNode::DecoratorButton(DecoratorButton {
            id: WidgetId(512),
            label: I18nKey::AtomButtonRole,
            icon: IconGlyph::Plus,
            variant: DecoratorButtonVariant::PrimaryFilled,
            state: InteractionState::Resting,
        }),
        LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
            id: WidgetId(513),
            label: I18nKey::AtomSwitchRole,
            checked: true,
            state: InteractionState::Resting,
        }),
        LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
            id: WidgetId(514),
            role_label: I18nKey::SegmentedGroupRole,
            kind: SegmentedGroupKind::CustomChip(SegmentedSeparator::Hairline),
            items: vec![SegmentedItem {
                id: WidgetId(541),
                label: I18nKey::AtomButtonRole,
                icon: IconGlyph::Camera,
            }],
            selected_index: 0,
            state: InteractionState::Resting,
        }),
    ]
}

fn column_controls_part_b() -> Result<Vec<LayoutNode>, vstrem_tokens::TokenError> {
    Ok(vec![
        LayoutNode::TelemetryBadge(TelemetryBadge {
            id: WidgetId(515),
            label: I18nKey::AtomButtonRole,
            value_text: "60".to_owned(),
            value_template: None,
            active: true,
        }),
        LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
            id: WidgetId(516),
            label: I18nKey::AtomButtonRole,
            spring: SpringSpec {
                stiffness: 320.0,
                damping_ratio: 0.8,
                allow_overshoot: true,
            },
            state: InteractionState::Resting,
        }),
        LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
            id: WidgetId(517),
            live_color: LabColor::new(50.0, 0.0, 0.0)?,
            staged_color: LabColor::new(50.0, 0.0, 0.0)?,
            variant: vstrem_ui_layout::CielabPickerVariant::Full,
            state: InteractionState::Resting,
        }),
    ])
}

fn build_inspector_root() -> Result<LayoutNode, vstrem_tokens::TokenError> {
    let mut col_children = column_controls_part_a();
    col_children.extend(column_controls_part_b()?);
    Ok(LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(500),
        title: I18nKey::AtomButtonRole,
        compact: false,
        children: vec![
            LayoutNode::Container {
                id: WidgetId(501),
                direction: StackDirection::Column,
                surface: SurfaceRole::Canvas,
                children: col_children,
            },
            LayoutNode::Box {
                id: WidgetId(502),
                direction: StackDirection::Row,
                surface: SurfaceRole::Canvas,
                layout: BoxLayout::default(),
                children: vec![
                    LayoutNode::DecoratorButton(DecoratorButton {
                        id: WidgetId(521),
                        label: I18nKey::AtomButtonRole,
                        icon: IconGlyph::Plus,
                        variant: DecoratorButtonVariant::Outlined,
                        state: InteractionState::Resting,
                    }),
                    LayoutNode::DecoratorButton(DecoratorButton {
                        id: WidgetId(522),
                        label: I18nKey::AtomButtonRole,
                        icon: IconGlyph::Minus,
                        variant: DecoratorButtonVariant::Outlined,
                        state: InteractionState::Resting,
                    }),
                ],
            },
            LayoutNode::DecoratorButton(DecoratorButton {
                id: WidgetId(530),
                label: I18nKey::AtomButtonRole,
                icon: IconGlyph::Check,
                variant: DecoratorButtonVariant::PrimaryFilled,
                state: InteractionState::Resting,
            }),
        ],
    }))
}

fn inspector_solved() -> SolvedLayout {
    SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: vec![
            ctrl(511, 16.0, 0.0, 180.0),
            ctrl(512, 16.0, 60.0, 180.0),
            ctrl(513, 16.0, 120.0, 180.0),
            ctrl(514, 16.0, 180.0, 180.0),
            ctrl(515, 16.0, 240.0, 180.0),
            ctrl(516, 16.0, 300.0, 180.0),
            ctrl(517, 16.0, 360.0, 180.0),
            ctrl(521, 16.0, 420.0, 100.0),
            ctrl(522, 120.0, 420.0, 100.0),
            ctrl(530, 16.0, 480.0, 256.0 * (0.85_f32 - 0.01_f32)),
        ],
        surfaces: vec![SurfaceBounds {
            id: WidgetId(500),
            surface: SurfaceRole::InspectorCard,
            x: 0.0,
            y: 0.0,
            width: 288.0,
            height: 600.0,
            z_layer: vstrem_ui_layout::ZLayer::Chrome,
        }],
        anatomy: BTreeMap::new(),
    }
}

#[test]
fn checks_all_full_row_inspector_widgets_nested_columns_and_ignores_multi_item_rows()
-> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let root = build_inspector_root()?;
    let solved = inspector_solved();
    let rep = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &solved,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "OK".to_owned(),
    );
    let ids: BTreeSet<WidgetId> = rep.inspector_width_waste.iter().map(|v| v.id).collect();
    assert_eq!(
        ids,
        BTreeSet::from([
            WidgetId(511),
            WidgetId(512),
            WidgetId(513),
            WidgetId(514),
            WidgetId(515),
            WidgetId(516),
            WidgetId(517),
        ])
    );
    Ok(())
}
