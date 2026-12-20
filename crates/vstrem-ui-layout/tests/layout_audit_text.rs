//! Strict audit tests for Rule 2 (`TextTruncationViolation`).

use std::collections::BTreeMap;

use vstrem_domain::UnitFloat;
use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::storybook::{StrictAuditConfig, StrictAuditInput, audit_layout_strict};
use vstrem_ui_layout::{
    ControlBounds, DecoratorButton, DecoratorButtonVariant, ExpressionDetectEditTile, IconGlyph,
    InteractionState, LayoutNode, M3ChipKind, MaterialChip, SegmentedGroupKind,
    SegmentedGroupMolecule, SegmentedItem, SegmentedSeparator, SolvedLayout, StackDirection,
    StagingCommitBar, SurfaceBounds, SurfaceRole, TelemetryBadge, TonalInspectorCard, WidgetId,
};

const fn ctrl(id: u64, y: f32, w: f32) -> ControlBounds {
    ControlBounds {
        id: WidgetId(id),
        x: 0.0,
        y,
        width: w,
        height: 56.0,
        min_hit_height: 56.0,
        label: I18nKey::AtomButtonRole,
        z_layer: vstrem_ui_layout::ZLayer::Chrome,
    }
}

fn text_atom_nodes() -> Vec<LayoutNode> {
    vec![
        LayoutNode::DecoratorButton(DecoratorButton {
            id: WidgetId(2),
            label: I18nKey::AtomButtonRole,
            icon: IconGlyph::Plus,
            variant: DecoratorButtonVariant::PrimaryFilled,
            state: InteractionState::Resting,
        }),
        LayoutNode::MaterialChip(MaterialChip {
            id: WidgetId(3),
            label: I18nKey::AtomButtonRole,
            icon: Some(IconGlyph::Check),
            kind: M3ChipKind::Filter,
            selected: true,
            state: InteractionState::Resting,
        }),
        LayoutNode::MaterialChip(MaterialChip {
            id: WidgetId(31),
            label: I18nKey::AtomButtonRole,
            icon: None,
            kind: M3ChipKind::Filter,
            selected: false,
            state: InteractionState::Resting,
        }),
        LayoutNode::TelemetryBadge(TelemetryBadge {
            id: WidgetId(4),
            label: I18nKey::AtomButtonRole,
            value_text: "120 FPS".to_owned(),
            value_template: None,
            active: true,
        }),
    ]
}

fn text_nodes_tree() -> LayoutNode {
    let mut children = text_atom_nodes();
    children.push(LayoutNode::ExpressionDetectEditTile(
        ExpressionDetectEditTile {
            id: WidgetId(41),
            label: I18nKey::AtomButtonRole,
            live_intensity: UnitFloat::clamped(0.5),
            live_detected: true,
            is_edit_target: false,
        },
    ));
    children.push(LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
        id: WidgetId(5),
        role_label: I18nKey::SegmentedGroupRole,
        kind: SegmentedGroupKind::CustomChip(SegmentedSeparator::Hairline),
        items: vec![
            SegmentedItem {
                id: WidgetId(51),
                label: I18nKey::AtomButtonRole,
                icon: IconGlyph::Camera,
            },
            SegmentedItem {
                id: WidgetId(52),
                label: I18nKey::AtomButtonRole,
                icon: IconGlyph::Face,
            },
        ],
        selected_index: 0,
        state: InteractionState::Resting,
    }));
    children.push(LayoutNode::StagingCommitBar(StagingCommitBar {
        id: WidgetId(6),
        pending_count: 2,
        state: InteractionState::Resting,
    }));
    LayoutNode::Container {
        id: WidgetId(1),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children,
    }
}

fn solved_with_widths(widths: [f32; 7]) -> SolvedLayout {
    SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: vec![
            ctrl(2, 0.0, widths[0]),
            ctrl(3, 70.0, widths[1]),
            ctrl(31, 140.0, widths[2]),
            ctrl(4, 210.0, widths[3]),
            ctrl(41, 280.0, widths[4]),
            ctrl(5, 350.0, widths[5]),
            ctrl(6, 420.0, widths[6]),
        ],
        surfaces: vec![],
        anatomy: BTreeMap::new(),
    }
}

#[test]
fn detects_text_truncation_and_passes_when_wide_enough() -> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let root = text_nodes_tree();
    let label = "Importer un modèle VRM";
    let tight = solved_with_widths([240.0, 240.0, 210.0, 240.0, 210.0, 420.0, 480.0]);
    let report = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &tight,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| label.to_owned(),
    );
    assert_eq!(report.text_truncations.len(), 8);
    let badge_tr = report.text_truncations.iter().find(|v| v.id == WidgetId(4));
    assert!(badge_tr.is_some_and(|v| (v.required_width - 283.6).abs() < 0.1));
    let seg_tr = report
        .text_truncations
        .iter()
        .find(|v| v.id == WidgetId(51));
    assert!(seg_tr.is_some_and(|v| (v.required_width - 224.8).abs() < 0.1));

    let roomy = solved_with_widths([248.8 - 0.01, 248.8, 216.8, 283.6, 224.8, 449.6, 497.6]);
    let ok = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &roomy,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| label.to_owned(),
    );
    assert_eq!(ok.text_truncations.len(), 0);
    Ok(())
}

#[test]
fn walks_inspector_card_children_for_text_truncation() -> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let card_root = LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(900),
        title: I18nKey::AtomButtonRole,
        compact: true,
        children: vec![LayoutNode::DecoratorButton(DecoratorButton {
            id: WidgetId(901),
            label: I18nKey::AtomButtonRole,
            icon: IconGlyph::Plus,
            variant: DecoratorButtonVariant::PrimaryFilled,
            state: InteractionState::Resting,
        })],
    });
    let card_solved = SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: vec![ctrl(901, 16.0, 100.0)],
        surfaces: vec![SurfaceBounds {
            id: WidgetId(900),
            surface: SurfaceRole::InspectorCard,
            x: 0.0,
            y: 0.0,
            width: 320.0,
            height: 200.0,
            z_layer: vstrem_ui_layout::ZLayer::Chrome,
        }],
        anatomy: BTreeMap::new(),
    };
    let card_rep = audit_layout_strict(
        &StrictAuditInput {
            root: &card_root,
            solved: &card_solved,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "Importer un modèle VRM".to_owned(),
    );
    assert_eq!(card_rep.text_truncations.len(), 1);
    Ok(())
}
