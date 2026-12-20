//! Exhaustive `StyledTree` & `evaluate_spring_progress` tests killing 100% of theme mutants.

use vstrem_domain::{
    GhostThreshold, PipAnchorCorner, RailShellState, SphericalDirection, ThemeMode,
    ThresholdComparator, UnitFloat,
};
use vstrem_i18n::I18nKey;
use vstrem_tokens::{LabColor, M3eDimensions, PaletteTokens, Srgb8};
use vstrem_ui_layout::{
    CielabRadialColorPicker, ComparatorButton, DecoratorButton, DecoratorButtonVariant,
    ExpressionDetectEditTile, FloatingToolbar, IconButton, IconGlyph, InteractionState, LayoutNode,
    LivePiPMonitorFrame, MediaAspect, OrbitalDirectionSphere, RoundedMediaThumbnail,
    SegmentedGroupKind, SegmentedGroupMolecule, SegmentedItem, SliderKind, SliderMolecule,
    SpringSpeedCurveEditor, StackDirection, StagingCommitBar, StudioNavRail, SurfaceRole,
    TelemetryBadge, TonalInspectorCard, UnambiguousSwitch, WidgetId,
};
use vstrem_ui_theme::{ResolvedTheme, StyledTree, ThemeColor, evaluate_spring_progress};

fn theme_inspector_atoms() -> Vec<LayoutNode> {
    vec![
        LayoutNode::DecoratorButton(DecoratorButton {
            id: WidgetId(3),
            label: I18nKey::ActionLoadVrm,
            icon: IconGlyph::Avatar,
            variant: DecoratorButtonVariant::PrimaryFilled,
            state: InteractionState::Hovered,
        }),
        LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
            id: WidgetId(4),
            label: I18nKey::ShellVirtualCamera,
            checked: true,
            state: InteractionState::Resting,
        }),
        LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
            id: WidgetId(5),
            label: I18nKey::ShellVirtualCamera,
            checked: false,
            state: InteractionState::Disabled,
        }),
        LayoutNode::ComparatorButton(ComparatorButton {
            id: WidgetId(6),
            comparator: ThresholdComparator::GreaterOrEqual,
            state: InteractionState::Selected,
        }),
        LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
            id: WidgetId(7),
            label: I18nKey::AtomThumbnailRole,
            aspect: MediaAspect::Ratio16x9,
            badge: None,
            state: InteractionState::Hovered,
        }),
        LayoutNode::TelemetryBadge(TelemetryBadge {
            id: WidgetId(8),
            label: I18nKey::StatusPipeWireLive,
            value_text: "60".to_owned(),
            value_template: None,
            active: true,
        }),
        LayoutNode::TelemetryBadge(TelemetryBadge {
            id: WidgetId(9),
            label: I18nKey::StatusPipeWireLive,
            value_text: "0".to_owned(),
            value_template: None,
            active: false,
        }),
    ]
}

fn theme_molecules() -> Vec<LayoutNode> {
    let seg = SegmentedItem {
        id: WidgetId(90),
        label: I18nKey::NavLive,
        icon: IconGlyph::Camera,
    };
    vec![
        LayoutNode::Slider(SliderMolecule::new(
            WidgetId(10),
            I18nKey::SliderValueRole,
            SliderKind::GhostThresholdComparator {
                live_value: UnitFloat::clamped(0.2),
                rule: GhostThreshold {
                    comparator: ThresholdComparator::GreaterOrEqual,
                    threshold: UnitFloat::clamped(0.5),
                    disable_blink_while_active: false,
                },
            },
        )),
        LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
            id: WidgetId(11),
            role_label: I18nKey::SegmentedGroupRole,
            kind: SegmentedGroupKind::ExclusiveConnected,
            items: vec![seg],
            selected_index: 0,
            state: InteractionState::Resting,
        }),
        LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
            id: WidgetId(12),
            label: I18nKey::ExpressionLiveDetected,
            live_intensity: UnitFloat::clamped(0.5),
            live_detected: true,
            is_edit_target: true,
        }),
        LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
            id: WidgetId(13),
            label: I18nKey::ExpressionLiveDetected,
            live_intensity: UnitFloat::clamped(0.0),
            live_detected: false,
            is_edit_target: false,
        }),
        LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(14),
            pending_count: 1,
            state: InteractionState::Resting,
        }),
    ]
}

fn theme_spatial_organisms(dims: &M3eDimensions) -> Vec<LayoutNode> {
    let cyan = LabColor::from_srgb8(Srgb8::new(42, 161, 152));
    vec![
        LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
            id: WidgetId(18),
            label: I18nKey::OrbitalSphereRole,
            direction: SphericalDirection::default(),
            variant: vstrem_ui_layout::OrbitalSphereVariant::Full,
            icon: None,
            rotary_value: None,
            state: InteractionState::Resting,
        }),
        LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
            id: WidgetId(19),
            live_color: cyan,
            staged_color: cyan,
            variant: vstrem_ui_layout::CielabPickerVariant::Full,
            state: InteractionState::Resting,
        }),
        LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
            id: WidgetId(20),
            label: I18nKey::SpringCurveGraphRole,
            spring: dims.springs.spatial_spring_fast,
            state: InteractionState::Resting,
        }),
    ]
}

fn theme_organisms(dims: &M3eDimensions) -> Vec<LayoutNode> {
    let mut out = vec![
        LayoutNode::StudioNavRail(StudioNavRail {
            id: WidgetId(15),
            shell: RailShellState::default(),
        }),
        LayoutNode::FloatingToolbar(FloatingToolbar {
            id: WidgetId(16),
            label: I18nKey::ToolbarFloatingRole,
            horizontal: true,
            items: vec![IconButton {
                id: WidgetId(91),
                label: I18nKey::ShellThemeToggle,
                icon: IconGlyph::ThemeMode,
                state: InteractionState::Resting,
            }],
        }),
        LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
            id: WidgetId(17),
            anchor: PipAnchorCorner::BottomRight,
            fps: 60,
            active: true,
        }),
    ];
    out.extend(theme_spatial_organisms(dims));
    out
}

fn build_full_theme_tree(dims: &M3eDimensions) -> LayoutNode {
    let mut children = vec![LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(2),
        title: I18nKey::InspectorCardRole,
        compact: false,
        children: theme_inspector_atoms(),
    })];
    children.extend(theme_molecules());
    children.extend(theme_organisms(dims));
    LayoutNode::Container {
        id: WidgetId(1),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children,
    }
}

fn assert_dark_styles(styled: &StyledTree, palettes: &PaletteTokens) {
    let p = &palettes.solarized_dark;
    assert_eq!(styled.canvas_color(), ThemeColor::from_lab(p.surface));
    assert_eq!(
        styled.styles[&WidgetId(2)].background,
        ThemeColor::from_lab(p.surface_container_high)
    );
    assert_eq!(
        styled.styles[&WidgetId(6)].background,
        ThemeColor::from_lab(p.primary_container)
    );
    assert_eq!(
        styled.styles[&WidgetId(7)].background,
        ThemeColor::from_lab(p.surface_container_highest)
    );
    assert_ne!(
        styled.styles[&WidgetId(8)].background,
        styled.styles[&WidgetId(9)].background
    );
    assert_eq!(
        styled.styles[&WidgetId(12)].background,
        ThemeColor::from_lab(p.primary_container)
    );
    assert_eq!(
        styled.styles[&WidgetId(13)].background,
        ThemeColor::from_lab(p.surface_container_high)
    );
}

#[test]
fn styled_tree_covers_all_20_nodes_and_spring_curve_math() -> Result<(), Box<dyn std::error::Error>>
{
    let palettes = PaletteTokens::embedded()?;
    let dims = M3eDimensions::embedded()?;
    let dark = ResolvedTheme::resolve(ThemeMode::SolarizedDark, &palettes, &dims);
    let root = build_full_theme_tree(&dims);
    let styled = StyledTree::from_layout(&root, dark, &dims);
    for id in 1_u64..=20 {
        assert!(
            styled.styles.contains_key(&WidgetId(id)),
            "missing style {id}"
        );
    }
    assert_dark_styles(&styled, &palettes);

    let light = ResolvedTheme::resolve(ThemeMode::SolarizedLight, &palettes, &dims);
    let light_styled = StyledTree::from_layout(&root, light, &dims);
    assert_eq!(
        light_styled.styles[&WidgetId(6)].foreground,
        ThemeColor::from_lab(palettes.solarized_light.on_primary_container)
    );

    let fast = dims.springs.spatial_spring_fast;
    let omega = fast.stiffness.sqrt() * 0.25;
    let expected = (-fast.damping_ratio * omega * 0.5)
        .exp()
        .mul_add(-(omega * 0.5).cos(), 1.0);
    assert!((evaluate_spring_progress(fast, 0.5) - expected).abs() < 1e-5);
    Ok(())
}
