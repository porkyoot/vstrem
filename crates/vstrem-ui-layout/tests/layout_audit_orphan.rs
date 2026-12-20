//! Strict audit tests for Rule 4 (`OrphanControlViolation`).

use std::collections::{BTreeMap, BTreeSet};

use vstrem_domain::UnitFloat;
use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::storybook::{
    AnatomyPart, OrphanControlKind, StrictAuditConfig, StrictAuditInput, audit_layout_strict,
};
use vstrem_ui_layout::{
    ControlBounds, IconGlyph, InteractionState, LayoutNode, NotchSpec, SliderKind, SliderMolecule,
    SolvedLayout, StackDirection, SurfaceRole, UnambiguousSwitch, WidgetId,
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

fn build_orphan_tree() -> LayoutNode {
    LayoutNode::Container {
        id: WidgetId(1),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
                id: WidgetId(10),
                label: I18nKey::AtomSwitchRole,
                checked: true,
                state: InteractionState::Resting,
            }),
            LayoutNode::Slider(SliderMolecule::new(
                WidgetId(11),
                I18nKey::SliderValueRole,
                SliderKind::VrStepperHorizontal {
                    value: UnitFloat::clamped(0.5),
                },
            )),
            LayoutNode::Slider(SliderMolecule::new(
                WidgetId(12),
                I18nKey::SliderValueRole,
                SliderKind::DiscreteNotchedIcon {
                    selected_index: 0,
                    notches: vec![NotchSpec {
                        icon: IconGlyph::AspectRatio,
                        caption: I18nKey::AtomButtonRole,
                    }],
                },
            )),
        ],
    }
}

fn complete_anatomy() -> BTreeMap<WidgetId, BTreeSet<AnatomyPart>> {
    BTreeMap::from([
        (WidgetId(10), BTreeSet::from([AnatomyPart::VisibleLabel])),
        (
            WidgetId(11),
            BTreeSet::from([
                AnatomyPart::VisibleLabel,
                AnatomyPart::SliderTrack,
                AnatomyPart::SliderSteppers,
            ]),
        ),
        (
            WidgetId(12),
            BTreeSet::from([
                AnatomyPart::VisibleLabel,
                AnatomyPart::SliderTrack,
                AnatomyPart::SliderNotches,
            ]),
        ),
    ])
}

fn base_controls() -> Vec<ControlBounds> {
    vec![
        ctrl(10, 0.0, 180.0),
        ctrl(11, 70.0, 224.0),
        ctrl(12, 140.0, 224.0),
    ]
}

#[test]
fn detects_orphan_switches_and_sliders() -> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let root = build_orphan_tree();
    let orphan = SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: base_controls(),
        surfaces: vec![],
        anatomy: BTreeMap::new(),
    };
    let rep = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &orphan,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "Gain".to_owned(),
    );
    assert_eq!(rep.orphan_controls.len(), 5);
    assert!(
        rep.orphan_controls
            .iter()
            .any(|v| v.kind == OrphanControlKind::SwitchMissingVisibleLabel)
    );
    Ok(())
}

#[test]
fn accepts_complete_anatomy_and_rejects_blank_labels() -> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let root = build_orphan_tree();
    let complete = SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: base_controls(),
        surfaces: vec![],
        anatomy: complete_anatomy(),
    };
    let ok = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &complete,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "Gain".to_owned(),
    );
    assert_eq!(ok.orphan_controls.len(), 0);
    let blank = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &complete,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| " ".to_owned(),
    );
    assert_eq!(blank.orphan_controls.len(), 3);
    Ok(())
}

#[test]
fn rejects_slider_with_track_but_missing_steppers() -> Result<(), vstrem_tokens::TokenError> {
    let dims = M3eDimensions::embedded()?;
    let root = build_orphan_tree();
    let partial = BTreeMap::from([(
        WidgetId(11),
        BTreeSet::from([AnatomyPart::VisibleLabel, AnatomyPart::SliderTrack]),
    )]);
    let solved = SolvedLayout {
        root_size: (1600.0, 1000.0),
        controls: base_controls(),
        surfaces: vec![],
        anatomy: partial,
    };
    let partial_rep = audit_layout_strict(
        &StrictAuditInput {
            root: &root,
            solved: &solved,
            dims: &dims,
            config: StrictAuditConfig::STANDARD_1600X1000,
        },
        &|_| "Gain".to_owned(),
    );
    assert!(
        partial_rep
            .orphan_controls
            .iter()
            .any(|v| v.id == WidgetId(11) && v.kind == OrphanControlKind::SliderMissingAnatomy)
    );
    Ok(())
}
