//! Lot 6 TDD verification of `StudioViewProps` bindings for screens `06`..`08` and `11`..`14`.

use glam::{Quat, Vec3};
use vstrem_domain::{
    AppState, ArkitBlendshape, AttachedProp, ExpressionBlendMode, FaceCameraSource,
    MToonShaderPreset, PipeWireTransportMode, PropGizmoMode, PropSlot, RailShellState,
    StageFxInstance, StageFxKind, UnitFloat,
};
use vstrem_ui_layout::{LayoutNode, SliderKind, pages::*, templates::StudioViewProps};

fn inspect_node(root: &LayoutNode, id: u64) -> Option<&LayoutNode> {
    match root {
        LayoutNode::UnambiguousSwitch(s) if s.id.0 == id => Some(root),
        LayoutNode::MaterialChip(c) if c.id.0 == id => Some(root),
        LayoutNode::TelemetryBadge(b) if b.id.0 == id => Some(root),
        LayoutNode::Slider(s) if s.id.0 == id => Some(root),
        LayoutNode::SegmentedGroup(g) if g.id.0 == id => Some(root),
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| inspect_node(c, id))
        }
        LayoutNode::TonalInspectorCard(c) => c.children.iter().find_map(|ch| inspect_node(ch, id)),
        _ => None,
    }
}

fn read_slider(root: &LayoutNode, id: u64) -> f32 {
    let Some(LayoutNode::Slider(s)) = inspect_node(root, id) else {
        return -1.0;
    };
    match s.kind {
        SliderKind::VrStepperHorizontal { value } | SliderKind::VrStepperVertical { value } => {
            value.get()
        }
        SliderKind::GhostThresholdComparator { rule, .. } => rule.threshold.get(),
        SliderKind::DiscreteNotchedIcon { .. } => -1.0,
    }
}

fn read_chip_selected(root: &LayoutNode, id: u64) -> Option<bool> {
    match inspect_node(root, id)? {
        LayoutNode::MaterialChip(c) => Some(c.selected),
        _ => None,
    }
}

fn read_seg_selected(root: &LayoutNode, id: u64) -> Option<usize> {
    match inspect_node(root, id)? {
        LayoutNode::SegmentedGroup(g) => Some(g.selected_index),
        _ => None,
    }
}

#[test]
fn screens_06_to_08_bind_camera_source_blink_clamps_and_spring_norm() {
    let live = AppState::default();
    let mut st = live.clone();
    st.tracking_tuning.camera_source = FaceCameraSource::Vmc;
    st.tracking_tuning.global_sensitivity = UnitFloat::clamped(0.61);
    st.expression.blink_interval = UnitFloat::clamped(0.25);
    st.expression.blink_speed = UnitFloat::clamped(0.90);
    let clamps = &mut st.tracking_tuning.ocular_clamps;
    clamps.blink_left.threshold = UnitFloat::clamped(0.71);
    clamps.blink_right.threshold = UnitFloat::clamped(0.72);
    clamps.look_up_down.threshold = UnitFloat::clamped(0.73);
    st.tracking_tuning.blend_mode = ExpressionBlendMode::Exclusive;
    st.tracking_tuning.mixer_sensitivity = UnitFloat::clamped(0.44);
    st.tracking_tuning.transition_stiffness = 430.0;
    st.tracking_tuning.transition_damping = 1.0;

    let props = StudioViewProps::from_app_state(&live, &st, &RailShellState::default(), 1);
    let s06 = build_screen_06_face_camera_thresholds(&props, None);
    assert_eq!(read_seg_selected(&s06, 5611), Some(1));
    assert!((read_slider(&s06, 5602) - 0.61).abs() < 1e-4);

    let s07 = build_screen_07_face_eyes_blink(&props, None);
    for (id, exp) in [
        (5709, 0.25),
        (5710, 0.90),
        (5711, 0.71),
        (5712, 0.72),
        (5713, 0.73),
    ] {
        assert!((read_slider(&s07, id) - exp).abs() < 1e-4);
    }

    let s08 = build_screen_08_face_transitions_spring(&props, None);
    assert_eq!(read_seg_selected(&s08, 5806), Some(2));
    for (id, exp) in [(5810, 0.44), (5812, 0.50), (5813, 0.50)] {
        assert!((read_slider(&s08, id) - exp).abs() < 1e-4);
    }
}

fn sample_late_screens_props() -> StudioViewProps {
    let mut live = AppState::default();
    live.expression
        .tracked_blendshapes
        .set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.5));
    let mut staged = live.clone();
    staged.mtoon = MToonShaderPreset::BackRim.to_params();
    "mic".clone_into(&mut staged.props.selected_prop_id);
    staged.props.gizmo_mode = PropGizmoMode::Scale;
    staged.props.physics_lag = true;
    staged.props.props.insert(
        "mic".into(),
        AttachedProp {
            id: "mic".into(),
            slot: PropSlot::Head,
            local_offset: Vec3::new(0.25, -0.10, 0.05),
            local_rotation: Quat::IDENTITY,
            scale: 1.5,
            visible: true,
        },
    );
    staged.stage_fx.active.push(StageFxInstance {
        id: 1,
        kind: StageFxKind::Sparkles,
        position: Vec3::ZERO,
        velocity: Vec3::ZERO,
        tint: staged.lighting.ambient_color,
        ttl_ms: 500,
    });
    let shell = RailShellState {
        virtual_camera_enabled: true,
        ..RailShellState::default()
    };
    StudioViewProps::from_app_state(&live, &staged, &shell, 1)
        .with_pipewire_mode(PipeWireTransportMode::CpuShmRgba)
}

#[test]
fn screens_11_to_14_reflect_active_preset_prop_offsets_particle_count_and_honest_dmabuf() {
    let props = sample_late_screens_props();
    let s11 = build_screen_11_ambiance_mtoon_shader(&props, None);
    assert_eq!(
        (
            read_chip_selected(&s11, 6106),
            read_chip_selected(&s11, 6108)
        ),
        (Some(false), Some(true))
    );

    let s12 = build_screen_12_props_anchors(&props, None);
    assert_eq!(
        (
            read_chip_selected(&s12, 6209),
            read_chip_selected(&s12, 6210)
        ),
        (Some(false), Some(true))
    );
    assert_eq!(read_seg_selected(&s12, 6214), Some(1));
    assert!((read_slider(&s12, 6218) - 0.50).abs() < 1e-4);
    assert!(matches!(
        inspect_node(&s12, 6219),
        Some(LayoutNode::TelemetryBadge(b)) if b.value_text == "+0.25m · -0.10m · +0.05m"
    ));

    let s13 = build_screen_13_particle_fx_creator(&props, None);
    assert!(matches!(
        inspect_node(&s13, 6341),
        Some(LayoutNode::TelemetryBadge(b)) if b.value_text == "1 / 64"
    ));

    let s14 = build_screen_14_system_telemetry_tui(&props, None);
    assert!(matches!(
        inspect_node(&s14, 6416),
        Some(LayoutNode::TelemetryBadge(b)) if b.value_text == "OK · CPU SHM" && b.active
    ));
    assert!(matches!(inspect_node(&s14, 6417), Some(LayoutNode::TelemetryBadge(b)) if !b.active));
    assert!(matches!(
        inspect_node(&s14, 6421),
        Some(LayoutNode::TelemetryBadge(b)) if b.value_text.starts_with("1 / 52")
    ));
}
