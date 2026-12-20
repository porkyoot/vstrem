//! Shared declarative UI fixture builders for `vstrem-ui-layout` integration tests.

use vstrem_domain::{
    GhostThreshold, PipAnchorCorner, RailShellState, SphericalDirection, ThresholdComparator,
    UnitFloat,
};
use vstrem_i18n::I18nKey;
use vstrem_tokens::{LabColor, SpringSpec, Srgb8};
use vstrem_ui_layout::{
    CielabRadialColorPicker, ComparatorButton, DecoratorButton, DecoratorButtonVariant,
    ExpressionDetectEditTile, FloatingToolbar, IconButton, IconGlyph, InteractionState, LayoutNode,
    LivePiPMonitorFrame, MediaAspect, NotchSpec, OrbitalDirectionSphere, RoundedMediaThumbnail,
    SegmentedGroupKind, SegmentedGroupMolecule, SegmentedItem, SegmentedSeparator, SliderKind,
    SliderMolecule, SpringSpeedCurveEditor, StackDirection, StagingCommitBar, StudioNavRail,
    SurfaceRole, TelemetryBadge, TonalInspectorCard, UnambiguousSwitch, WidgetId,
};

#[derive(Clone, Copy)]
pub struct SampleConfig {
    pub compact: bool,
    pub horizontal_tb: bool,
}

pub fn sample_atoms() -> Vec<LayoutNode> {
    vec![
        LayoutNode::DecoratorButton(DecoratorButton {
            id: WidgetId(2),
            label: I18nKey::ActionLoadVrm,
            icon: IconGlyph::Avatar,
            variant: DecoratorButtonVariant::PrimaryFilled,
            state: InteractionState::Resting,
        }),
        LayoutNode::UnambiguousSwitch(UnambiguousSwitch {
            id: WidgetId(3),
            label: I18nKey::ShellVirtualCamera,
            checked: true,
            state: InteractionState::Selected,
        }),
        LayoutNode::ComparatorButton(ComparatorButton {
            id: WidgetId(4),
            comparator: ThresholdComparator::LessOrEqual,
            state: InteractionState::Resting,
        }),
        LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
            id: WidgetId(5),
            label: I18nKey::AtomThumbnailRole,
            aspect: MediaAspect::Ratio16x9,
            badge: Some(I18nKey::StatusPipeWireLive),
            state: InteractionState::Resting,
        }),
        LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
            id: WidgetId(6),
            label: I18nKey::AtomThumbnailRole,
            aspect: MediaAspect::Square1x1,
            badge: None,
            state: InteractionState::Resting,
        }),
        LayoutNode::TelemetryBadge(TelemetryBadge {
            id: WidgetId(7),
            label: I18nKey::StatusPipeWireLive,
            value_text: "120 FPS".to_owned(),
            value_template: None,
            active: true,
        }),
    ]
}

pub fn sample_sliders() -> Vec<LayoutNode> {
    let notch = NotchSpec {
        icon: IconGlyph::AspectRatio,
        caption: I18nKey::NavLive,
    };
    vec![
        LayoutNode::Slider(SliderMolecule::new(
            WidgetId(8),
            I18nKey::SliderValueRole,
            SliderKind::VrStepperHorizontal {
                value: UnitFloat::clamped(0.5),
            },
        )),
        LayoutNode::Slider(SliderMolecule::new(
            WidgetId(9),
            I18nKey::SliderValueRole,
            SliderKind::VrStepperVertical {
                value: UnitFloat::clamped(0.5),
            },
        )),
        LayoutNode::Slider(SliderMolecule::new(
            WidgetId(10),
            I18nKey::SliderValueRole,
            SliderKind::DiscreteNotchedIcon {
                selected_index: 1,
                notches: vec![notch; 3],
            },
        )),
        LayoutNode::Slider(SliderMolecule::new(
            WidgetId(11),
            I18nKey::SliderValueRole,
            SliderKind::GhostThresholdComparator {
                live_value: UnitFloat::clamped(0.3),
                rule: GhostThreshold {
                    comparator: ThresholdComparator::GreaterOrEqual,
                    threshold: UnitFloat::clamped(0.75),
                    disable_blink_while_active: false,
                },
            },
        )),
    ]
}

pub fn sample_molecules() -> Vec<LayoutNode> {
    let seg = SegmentedItem {
        id: WidgetId(90),
        label: I18nKey::NavLive,
        icon: IconGlyph::Camera,
    };
    let mut nodes = sample_sliders();
    nodes.extend([
        LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
            id: WidgetId(12),
            role_label: I18nKey::SegmentedGroupRole,
            kind: SegmentedGroupKind::CustomChip(SegmentedSeparator::SplitCut),
            items: vec![seg; 3],
            selected_index: 0,
            state: InteractionState::Resting,
        }),
        LayoutNode::ExpressionDetectEditTile(ExpressionDetectEditTile {
            id: WidgetId(13),
            label: I18nKey::ExpressionLiveDetected,
            live_intensity: UnitFloat::clamped(0.6),
            live_detected: true,
            is_edit_target: true,
        }),
        LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(14),
            pending_count: 2,
            state: InteractionState::Resting,
        }),
    ]);
    nodes
}

fn sample_editors() -> Vec<LayoutNode> {
    let cyan = LabColor::from_srgb8(Srgb8::new(42, 161, 152));
    let spring = SpringSpec {
        stiffness: 420.0,
        damping_ratio: 0.76,
        allow_overshoot: true,
    };
    vec![
        LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
            id: WidgetId(19),
            label: I18nKey::OrbitalSphereRole,
            direction: SphericalDirection::default(),
            variant: vstrem_ui_layout::OrbitalSphereVariant::Full,
            icon: None,
            rotary_value: None,
            state: InteractionState::Resting,
        }),
        LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
            id: WidgetId(20),
            live_color: cyan,
            staged_color: cyan,
            variant: vstrem_ui_layout::CielabPickerVariant::Full,
            state: InteractionState::Resting,
        }),
        LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
            id: WidgetId(21),
            label: I18nKey::SpringCurveGraphRole,
            spring,
            state: InteractionState::Resting,
        }),
    ]
}

pub fn sample_organisms(horizontal_tb: bool) -> Vec<LayoutNode> {
    let tb_item = IconButton {
        id: WidgetId(91),
        label: I18nKey::ShellThemeToggle,
        icon: IconGlyph::ThemeMode,
        state: InteractionState::Resting,
    };
    let mut nodes = vec![
        LayoutNode::StudioNavRail(StudioNavRail {
            id: WidgetId(15),
            shell: RailShellState::default(),
        }),
        LayoutNode::FloatingToolbar(FloatingToolbar {
            id: WidgetId(16),
            label: I18nKey::ToolbarFloatingRole,
            horizontal: horizontal_tb,
            items: vec![tb_item; 2],
        }),
        LayoutNode::FloatingToolbar(FloatingToolbar {
            id: WidgetId(17),
            label: I18nKey::ToolbarFloatingRole,
            horizontal: !horizontal_tb,
            items: vec![tb_item; 2],
        }),
        LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
            id: WidgetId(18),
            anchor: PipAnchorCorner::BottomRight,
            fps: 60,
            active: true,
        }),
    ];
    nodes.extend(sample_editors());
    nodes
}

pub fn sample_tree(cfg: SampleConfig) -> LayoutNode {
    let mut insp = sample_atoms();
    insp.extend(sample_molecules());
    LayoutNode::Container {
        id: WidgetId(1),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::TonalInspectorCard(TonalInspectorCard {
                id: WidgetId(50),
                title: I18nKey::InspectorCardRole,
                compact: cfg.compact,
                children: insp,
            }),
            LayoutNode::Container {
                id: WidgetId(51),
                direction: StackDirection::Column,
                surface: SurfaceRole::Canvas,
                children: sample_organisms(cfg.horizontal_tb),
            },
        ],
    }
}
