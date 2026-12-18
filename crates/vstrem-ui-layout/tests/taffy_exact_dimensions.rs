//! Exact `taffy` dimension and spacing assertions killing arithmetic/style mutants.

mod common;

use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::{LayoutNode, TonalInspectorCard, WidgetId, solve_layout};

use common::{SampleConfig, sample_tree};

struct ExpSize {
    id: u64,
    w: f32,
    h: f32,
}

impl ExpSize {
    const fn new(id: u64, w: f32, h: f32) -> Self {
        Self { id, w, h }
    }
}

fn expected_sizes(dims: &M3eDimensions) -> Vec<ExpSize> {
    let h = dims.split_stage.vr_min_hit_target;
    let tb_h = dims.split_stage.floating_toolbar_height;
    let insp_w = dims
        .spacing
        .friend_group
        .mul_add(-2.0, dims.split_stage.inspector_width_standard);
    vec![
        ExpSize::new(2, insp_w, h),
        ExpSize::new(3, insp_w, h),
        ExpSize::new(4, h, h),
        ExpSize::new(5, (h * 3.4).round(), h * 2.0),
        ExpSize::new(6, (h * 2.9).round(), (h * 2.9).round()),
        ExpSize::new(7, insp_w, h),
        ExpSize::new(8, insp_w, h),
        ExpSize::new(9, h, h * 3.0),
        ExpSize::new(10, insp_w, h),
        ExpSize::new(11, insp_w, h),
        ExpSize::new(12, insp_w, h),
        ExpSize::new(13, (h * 5.1).round(), h),
        ExpSize::new(14, insp_w, h),
        ExpSize::new(15, dims.split_stage.nav_rail_width, h * 6.0),
        ExpSize::new(16, tb_h * 2.0, tb_h),
        ExpSize::new(17, tb_h, tb_h * 2.0),
        ExpSize::new(18, h * 3.5, h * 2.0),
        ExpSize::new(19, h * 2.5, h * 2.5),
        ExpSize::new(20, h * 4.5, h * 5.5),
        ExpSize::new(21, h * 4.5, h * 3.0),
    ]
}

#[test]
fn solves_exact_dimensions_for_every_primitive_and_gap() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let h = dims.split_stage.vr_min_hit_target;
    let root = sample_tree(SampleConfig {
        compact: false,
        horizontal_tb: true,
    });
    let solved = solve_layout(&root, &dims, 2400, 4000)?;
    for exp in expected_sizes(&dims) {
        let c = solved
            .controls
            .iter()
            .find(|c| c.id == WidgetId(exp.id))
            .ok_or("missing ctrl")?;
        assert!(
            (c.width - exp.w).abs() < 0.01 && (c.height - exp.h).abs() < 0.01,
            "id={} got=({}, {}) expected=({}, {})",
            exp.id,
            c.width,
            c.height,
            exp.w,
            exp.h
        );
    }
    let (c0, c1) = (&solved.controls[0], &solved.controls[1]);
    assert!((c1.y - (c0.y + c0.height + 4.0)).abs() < 0.01);

    let insp = LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(50),
        title: I18nKey::InspectorCardRole,
        compact: true,
        children: vec![],
    });
    let insp_s = solve_layout(&insp, &dims, 200, 600)?;
    assert!((insp_s.root_size.0 - dims.split_stage.inspector_width_compact).abs() < 0.01);
    assert!((insp_s.root_size.1 - h).abs() < 0.01);
    Ok(())
}

fn assert_expected_set(
    solved: &vstrem_ui_layout::SolvedLayout,
    expected: &[ExpSize],
) -> Result<(), Box<dyn std::error::Error>> {
    for exp in expected {
        let c = solved
            .controls
            .iter()
            .find(|c| c.id == WidgetId(exp.id))
            .ok_or("missing ctrl")?;
        assert!(
            (c.width - exp.w).abs() < 0.01 && (c.height - exp.h).abs() < 0.01,
            "id={} got=({}, {}) expected=({}, {})",
            exp.id,
            c.width,
            c.height,
            exp.w,
            exp.h
        );
    }
    Ok(())
}

#[test]
fn solves_unstretched_and_min_dimensions() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let h = dims.split_stage.vr_min_hit_target;
    let mut items = common::sample_atoms();
    items.extend(common::sample_molecules());
    items.extend(common::sample_organisms(true));
    items.push(LayoutNode::MaterialChip(vstrem_ui_layout::MaterialChip {
        id: WidgetId(91),
        label: I18nKey::NavLive,
        icon: None,
        kind: vstrem_ui_layout::M3ChipKind::Filter,
        selected: false,
        state: vstrem_ui_layout::InteractionState::Resting,
    }));
    let unstretched = LayoutNode::Box {
        id: WidgetId(90),
        direction: vstrem_ui_layout::StackDirection::Row,
        surface: vstrem_ui_layout::SurfaceRole::Canvas,
        layout: vstrem_ui_layout::BoxLayout::default(),
        children: items,
    };
    let row_s = solve_layout(&unstretched, &dims, 8000, 4000)?;
    assert_expected_set(
        &row_s,
        &[
            ExpSize::new(7, 287.0, h),
            ExpSize::new(12, (h * 1.65 * 3.0).round(), h),
            ExpSize::new(91, 116.0, h),
        ],
    )?;
    Ok(())
}

#[test]
fn solves_extra_organism_and_media_dimensions() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let h = dims.split_stage.vr_min_hit_target;
    let extra = LayoutNode::Box {
        id: WidgetId(200),
        direction: vstrem_ui_layout::StackDirection::Row,
        surface: vstrem_ui_layout::SurfaceRole::Canvas,
        layout: vstrem_ui_layout::BoxLayout::default(),
        children: vec![
            LayoutNode::ShapeCrop(vstrem_ui_layout::ShapeCropDecorator {
                id: WidgetId(201),
                shape: vstrem_ui_layout::MaterialShape::Circle,
                label: I18nKey::AtomThumbnailRole,
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
            LayoutNode::MaterialIcon(vstrem_ui_layout::MaterialIconNode {
                id: WidgetId(202),
                spec: vstrem_ui_layout::MaterialSymbolSpec::new("home"),
                label: I18nKey::AtomButtonRole,
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
            LayoutNode::SegmentedGroup(vstrem_ui_layout::SegmentedGroupMolecule {
                id: WidgetId(203),
                role_label: I18nKey::NavLive,
                kind: vstrem_ui_layout::SegmentedGroupKind::default(),
                items: vec![
                    vstrem_ui_layout::SegmentedItem {
                        id: WidgetId(210),
                        label: I18nKey::NavLive,
                        icon: vstrem_ui_layout::IconGlyph::Camera,
                    },
                    vstrem_ui_layout::SegmentedItem {
                        id: WidgetId(211),
                        label: I18nKey::NavFace,
                        icon: vstrem_ui_layout::IconGlyph::Face,
                    },
                ],
                selected_index: 0,
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
            LayoutNode::OrbitalDirectionSphere(vstrem_ui_layout::OrbitalDirectionSphere {
                id: WidgetId(204),
                label: I18nKey::NavAmbiance,
                direction: vstrem_domain::SphericalDirection::default(),
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
            LayoutNode::CielabRadialColorPicker(vstrem_ui_layout::CielabRadialColorPicker {
                id: WidgetId(205),
                live_color: vstrem_tokens::LabColor::new(50.0, 0.0, 0.0)?,
                staged_color: vstrem_tokens::LabColor::new(50.0, 0.0, 0.0)?,
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
            LayoutNode::SpringSpeedCurveEditor(vstrem_ui_layout::SpringSpeedCurveEditor {
                id: WidgetId(206),
                label: I18nKey::NavFace,
                spring: dims.springs.spatial_spring_default,
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
        ],
    };
    let extra_s = solve_layout(&extra, &dims, 8000, 4000)?;
    assert_expected_set(
        &extra_s,
        &[
            ExpSize::new(201, (h * 1.66).round(), (h * 1.55).round()),
            ExpSize::new(202, (h * 3.0).round(), (h * 1.85).round()),
            ExpSize::new(203, (h * 1.65 * 2.0).round(), h),
            ExpSize::new(204, (h * 2.5).round(), (h * 2.5).round()),
            ExpSize::new(205, (h * 4.5).round(), (h * 5.5).round()),
            ExpSize::new(206, (h * 4.0).round(), (h * 3.0).round()),
        ],
    )?;
    Ok(())
}

#[test]
fn solves_hug_content_thresholds() -> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let h = dims.split_stage.vr_min_hit_target;
    let hug_tree = LayoutNode::Container {
        id: WidgetId(300),
        direction: vstrem_ui_layout::StackDirection::Row,
        surface: vstrem_ui_layout::SurfaceRole::Canvas,
        children: vec![
            LayoutNode::UnambiguousSwitch(vstrem_ui_layout::UnambiguousSwitch {
                id: WidgetId(301),
                label: I18nKey::ShellVirtualCamera,
                checked: true,
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
            LayoutNode::MaterialChip(vstrem_ui_layout::MaterialChip {
                id: WidgetId(302),
                kind: vstrem_ui_layout::M3ChipKind::Assist,
                label: I18nKey::NavLive,
                icon: None,
                selected: false,
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
            LayoutNode::RoundedMediaThumbnail(vstrem_ui_layout::RoundedMediaThumbnail {
                id: WidgetId(303),
                label: I18nKey::StagingCommitToLive,
                aspect: vstrem_ui_layout::MediaAspect::Square1x1,
                badge: None,
                state: vstrem_ui_layout::InteractionState::Resting,
            }),
            LayoutNode::TelemetryBadge(vstrem_ui_layout::TelemetryBadge {
                id: WidgetId(304),
                label: I18nKey::NavLive,
                value_text: "1%".to_owned(),
                value_template: None,
                active: true,
            }),
        ],
    };
    let hug_s = solve_layout(&hug_tree, &dims, 8000, 4000)?;
    assert_expected_set(
        &hug_s,
        &[
            ExpSize::new(301, 227.0, h),
            ExpSize::new(302, (h * 1.8).round(), h),
            ExpSize::new(303, 186.0, 186.0),
            ExpSize::new(304, (h * 3.2).round(), h),
        ],
    )?;
    Ok(())
}
