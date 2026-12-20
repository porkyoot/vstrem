//! Lot 6 TDD verification of `StudioViewProps` bindings for screens `01`..`05` and `09`.

use glam::{Quat, Vec3};
use vstrem_domain::{
    AppState, AttachedProp, BoneGizmoMode, CameraPresetSlot, HumanoidBone, PropSlot,
    RailShellState, SpringBoneGroup, SymmetricBoneOffset, UnitFloat,
};
use vstrem_i18n::{FluentLocalizer, FluentValue, UiLocale};
use vstrem_ui_layout::{
    InteractionState, LayoutNode, SliderKind, pages::*, templates::StudioViewProps,
};

const fn leaf_widget_id(node: &LayoutNode) -> Option<u64> {
    match node {
        LayoutNode::UnambiguousSwitch(s) => Some(s.id.0),
        LayoutNode::MaterialChip(c) => Some(c.id.0),
        LayoutNode::RoundedMediaThumbnail(t) => Some(t.id.0),
        LayoutNode::TelemetryBadge(b) => Some(b.id.0),
        LayoutNode::Slider(s) => Some(s.id.0),
        LayoutNode::SegmentedGroup(g) => Some(g.id.0),
        LayoutNode::OrbitalDirectionSphere(o) => Some(o.id.0),
        _ => None,
    }
}

fn find_node(root: &LayoutNode, target: u64) -> Option<&LayoutNode> {
    if leaf_widget_id(root) == Some(target) {
        return Some(root);
    }
    match root {
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            children.iter().find_map(|c| find_node(c, target))
        }
        LayoutNode::TonalInspectorCard(c) => c.children.iter().find_map(|ch| find_node(ch, target)),
        _ => None,
    }
}

fn switch_on(root: &LayoutNode, id: u64) -> Option<bool> {
    match find_node(root, id)? {
        LayoutNode::UnambiguousSwitch(s) => Some(s.checked),
        _ => None,
    }
}

fn chip_sel(root: &LayoutNode, id: u64) -> Option<bool> {
    match find_node(root, id)? {
        LayoutNode::MaterialChip(c) => Some(c.selected),
        _ => None,
    }
}

fn slider_val(root: &LayoutNode, id: u64) -> Option<f32> {
    match find_node(root, id)? {
        LayoutNode::Slider(s) => match s.kind {
            SliderKind::VrStepperHorizontal { value } | SliderKind::VrStepperVertical { value } => {
                Some(value.get())
            }
            SliderKind::GhostThresholdComparator { rule, .. } => Some(rule.threshold.get()),
            SliderKind::DiscreteNotchedIcon { .. } => None,
        },
        _ => None,
    }
}

fn seg_idx(root: &LayoutNode, id: u64) -> Option<usize> {
    match find_node(root, id)? {
        LayoutNode::SegmentedGroup(g) => Some(g.selected_index),
        _ => None,
    }
}

fn sample_live_and_library_props() -> StudioViewProps {
    let mut live = AppState::default();
    live.camera.active_preset = Some(CameraPresetSlot::Slot3);
    live.camera.distance = 2.1;
    live.wind.speed = UnitFloat::clamped(0.65);
    live.lighting.key_light.intensity = UnitFloat::clamped(0.42);
    live.props.props.insert(
        "glasses".to_owned(),
        AttachedProp {
            id: "glasses".to_owned(),
            slot: PropSlot::Head,
            local_offset: Vec3::ZERO,
            local_rotation: Quat::IDENTITY,
            scale: 1.0,
            visible: true,
        },
    );
    let mut staged = live.clone();
    staged.avatar_library.show_vrm0x = false;
    staged.avatar_path = Some(staged.avatar_library.entries[2].path.clone());
    StudioViewProps::from_app_state(&live, &staged, &RailShellState::default(), 1)
}

#[test]
fn screen_01_and_02_bind_real_props_camera_rotary_spheres_and_vrm_library() {
    let props = sample_live_and_library_props();
    let s01 = build_screen_01_live_studio(&props, None);
    assert_eq!(
        (switch_on(&s01, 5111), switch_on(&s01, 5113)),
        (Some(false), Some(true))
    );
    assert_eq!(
        (chip_sel(&s01, 5102), chip_sel(&s01, 5104)),
        (Some(false), Some(true))
    );
    assert!((slider_val(&s01, 5153).unwrap_or(-1.0) - 0.5).abs() < 1e-4);
    assert!(matches!(
        find_node(&s01, 5131),
        Some(LayoutNode::OrbitalDirectionSphere(o)) if o.rotary_value == Some(UnitFloat::clamped(0.65))
    ));
    assert!(matches!(
        find_node(&s01, 5132),
        Some(LayoutNode::OrbitalDirectionSphere(o)) if o.rotary_value == Some(UnitFloat::clamped(0.42))
    ));

    let s02 = build_screen_02_avatar_library(&props, None);
    assert_eq!(
        (chip_sel(&s02, 5203), chip_sel(&s02, 5204)),
        (Some(true), Some(false))
    );
    assert!(matches!(
        find_node(&s02, 5207),
        Some(LayoutNode::RoundedMediaThumbnail(t)) if t.state == InteractionState::Disabled
    ));
    assert!(matches!(
        find_node(&s02, 5208),
        Some(LayoutNode::RoundedMediaThumbnail(t)) if t.state == InteractionState::Selected
    ));
}

fn sample_bone_and_spring_state() -> AppState {
    let mut st = AppState::default();
    st.tracking_tuning.selected_bone = HumanoidBone::Head;
    st.tracking_tuning.bone_gizmo_mode = BoneGizmoMode::Translate;
    st.bone_offsets.insert(
        HumanoidBone::Head,
        SymmetricBoneOffset {
            bone: HumanoidBone::Head,
            euler_offset_rad: Vec3::new(10.0, -5.0, 15.0) * (core::f32::consts::PI / 180.0),
            mirror_symmetry: false,
        },
    );
    st.spring_groups = vec![
        SpringBoneGroup {
            name: "Hair".into(),
            stiffness: UnitFloat::clamped(0.8),
            damping: UnitFloat::clamped(0.4),
            gravity: UnitFloat::clamped(0.5),
            affected_by_wind: true,
        },
        SpringBoneGroup {
            name: "Ears".into(),
            stiffness: UnitFloat::clamped(0.3),
            damping: UnitFloat::clamped(0.7),
            gravity: UnitFloat::clamped(0.2),
            affected_by_wind: false,
        },
    ];
    st.tracking_tuning.selected_spring_group = 1;
    st.wind.enabled = true;
    st.wind.periodic_gusts = false;
    st.wind.speed = UnitFloat::clamped(0.33);
    st.wind.gust_peak = UnitFloat::clamped(0.77);
    st.wind.gust_interval = UnitFloat::clamped(0.88);
    st
}

#[test]
fn screens_04_05_and_09_bind_distinct_bones_spring_groups_and_wind() {
    let live = AppState::default();
    let st = sample_bone_and_spring_state();
    let props = StudioViewProps::from_app_state(&live, &st, &RailShellState::default(), 2);
    let s04 = build_screen_04_avatar_bone_offsets(&props, None);
    assert_eq!(seg_idx(&s04, 5402), Some(1));
    if let Some(LayoutNode::TelemetryBadge(b)) = find_node(&s04, 5405)
        && let Some(t) = &b.value_template
    {
        let args: Vec<(&str, FluentValue<'_>)> = t
            .args
            .iter()
            .map(|(k, v)| (k.as_str(), FluentValue::from(v.as_str())))
            .collect();
        let txt = FluentLocalizer::load(UiLocale::EnUs).format_with_args(t.key, &args);
        assert!(
            txt.contains("Head") && txt.contains("+10°,-5°,+15°"),
            "{txt}"
        );
    }

    let s05 = build_screen_05_avatar_spring_bones(&props, None);
    assert_eq!(
        (chip_sel(&s05, 5503), chip_sel(&s05, 5504)),
        (Some(false), Some(true))
    );
    assert_eq!(switch_on(&s05, 5509), Some(false));
    assert!((slider_val(&s05, 5506).unwrap_or(-1.0) - 0.3).abs() < 1e-4);

    let s09 = build_screen_09_ambiance_wind(&props, None);
    assert_eq!(
        (switch_on(&s09, 5903), switch_on(&s09, 5907)),
        (Some(true), Some(false))
    );
    for (id, exp) in [(5905, 0.33), (5908, 0.77), (5909, 0.88)] {
        assert!((slider_val(&s09, id).unwrap_or(-1.0) - exp).abs() < 1e-4);
    }
}
