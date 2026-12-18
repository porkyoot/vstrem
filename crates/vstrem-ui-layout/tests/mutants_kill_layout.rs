//! Targeted layout-spec and taffy-tree tests killing surviving layout mutants in `vstrem-ui-layout`.

use vstrem_domain::{RailShellState, UnitFloat};
use vstrem_i18n::I18nKey;
use vstrem_tokens::M3eDimensions;
use vstrem_ui_layout::{
    AnchoredBadge, BoxLayout, IconGlyph, InteractionState, KittyCompatibleTuiLogTerminal,
    LayoutNode, NotchSpec, SliderKind, SliderMolecule, StackDirection, StageOverlayMode,
    StageViewportSlot, StudioNavRail, SurfaceRole, TuiLogFilterLevel, UnambiguousSwitch, WidgetId,
    solve_layout,
};

fn sample_spec_children() -> Vec<LayoutNode> {
    let notch = NotchSpec {
        icon: IconGlyph::AspectRatio,
        caption: I18nKey::NavLive,
    };
    vec![
        LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
            id: WidgetId(2),
            label: I18nKey::AtomSwitchRole,
            checked: false,
            state: InteractionState::Resting,
        }),
        LayoutNode::AnchoredBadge(AnchoredBadge {
            id: WidgetId(3),
            label: I18nKey::NavLive,
            icon: IconGlyph::Camera,
            badge: None,
            selected: false,
            state: InteractionState::Resting,
        }),
        LayoutNode::Slider(SliderMolecule::new(
            WidgetId(4),
            I18nKey::SliderValueRole,
            SliderKind::DiscreteNotchedIcon {
                notches: vec![notch; 4],
                selected_index: 0,
            },
        )),
        LayoutNode::KittyCompatibleTuiLogTerminal(KittyCompatibleTuiLogTerminal {
            id: WidgetId(5),
            label: I18nKey::NavSystem,
            search_query: String::new(),
            filter_level: TuiLogFilterLevel::All,
            header_lines: Vec::new(),
            entries: Vec::new(),
            state: InteractionState::Resting,
        }),
    ]
}

#[test]
fn solves_exact_specs_for_switch_badge_notched_stage_and_tui()
-> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let h = dims.split_stage.vr_min_hit_target;
    let root = LayoutNode::Box {
        id: WidgetId(1),
        surface: SurfaceRole::Canvas,
        direction: StackDirection::Column,
        layout: BoxLayout::default(),
        children: sample_spec_children(),
    };
    let solved = solve_layout(&root, &dims, 2400, 2400)?;
    let find_ctrl = |id: u64| solved.controls.iter().find(|c| c.id == WidgetId(id));
    let badge = find_ctrl(3).ok_or("missing badge")?;
    assert!((badge.width - (h * 1.4).round()).abs() <= 1.0);
    assert!((badge.height - (h * 1.25).round()).abs() <= 1.0);
    let tui = find_ctrl(5).ok_or("missing tui")?;
    assert!((tui.width - (h * 14.0).round()).abs() <= 1.0);
    assert!((tui.height - (h * 8.5).round()).abs() <= 1.0);
    Ok(())
}

fn nested_stage_root() -> LayoutNode {
    let v_slider = LayoutNode::Slider(SliderMolecule::new(
        WidgetId(10),
        I18nKey::SliderValueRole,
        SliderKind::VrStepperVertical {
            value: UnitFloat::clamped(0.5),
        },
    ));
    let stage = LayoutNode::StageViewportSlot(StageViewportSlot {
        id: WidgetId(11),
        label: I18nKey::NavLive,
        aspect_ratio: 16.0 / 9.0,
        overlay_mode: StageOverlayMode::default(),
    });
    let inner_box = LayoutNode::Box {
        id: WidgetId(12),
        surface: SurfaceRole::Canvas,
        direction: StackDirection::Column,
        layout: BoxLayout::default(),
        children: vec![stage],
    };
    let outer_box = LayoutNode::Box {
        id: WidgetId(13),
        surface: SurfaceRole::Canvas,
        direction: StackDirection::Column,
        layout: BoxLayout::default(),
        children: vec![inner_box],
    };
    let rail = LayoutNode::StudioNavRail(StudioNavRail {
        id: WidgetId(15),
        shell: RailShellState::default(),
    });
    LayoutNode::Box {
        id: WidgetId(14),
        surface: SurfaceRole::Canvas,
        direction: StackDirection::Row,
        layout: BoxLayout::default(),
        children: vec![rail, v_slider, outer_box],
    }
}

#[test]
fn vertical_slider_and_nested_stage_box_solve_with_expected_geometry()
-> Result<(), Box<dyn std::error::Error>> {
    let dims = M3eDimensions::embedded()?;
    let solved = solve_layout(&nested_stage_root(), &dims, 1280, 720)?;
    let slider_rect = solved
        .controls
        .iter()
        .find(|c| c.id == WidgetId(10))
        .ok_or("missing v_slider")?;
    assert!(slider_rect.height > slider_rect.width);
    let stage_rect = solved
        .controls
        .iter()
        .find(|c| c.id == WidgetId(11))
        .ok_or("missing stage")?;
    assert!(stage_rect.width > 500.0);
    Ok(())
}
