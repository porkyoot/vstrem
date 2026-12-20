//! Targeted mutant-killing tests for `vstrem-ui-layout` (a11y, icons, pages, templates).

#[path = "common/mutants_kill_helpers.rs"]
mod mutants_kill_helpers;

use accesskit::Action;
use mutants_kill_helpers::{default_props, find_a11y, find_layout, find_tui};
use vstrem_domain::{
    AppState, CameraPresetSlot, EmotionPreset, PipeWireTransportMode, RailShellState,
    ScreenColorSync, TurntableState, UnitFloat,
};
use vstrem_i18n::I18nKey;
use vstrem_ui_layout::icons::{SvgViewBox, parse_svg_path_contours, rasterize_contours_alpha};
use vstrem_ui_layout::pages::{
    build_screen_01_live_studio, build_screen_02_avatar_library,
    build_screen_06_face_camera_thresholds, build_screen_08_face_transitions_spring,
    build_screen_12_props_anchors, build_screen_13_particle_fx_creator,
    build_screen_14_system_telemetry_tui,
};
use vstrem_ui_layout::templates::StudioViewProps;
use vstrem_ui_layout::{IconGlyph, InteractionState, LayoutNode, build_accesskit_tree};

#[test]
fn a11y_gates_range_and_click_actions_on_disabled_state() {
    let props = default_props();
    let en08 = build_screen_08_face_transitions_spring(&props, Some(InteractionState::Resting));
    let en_tree = build_accesskit_tree(&en08, &|k: I18nKey| format!("{k:?}"));
    assert!(find_a11y(&en_tree.nodes, 5810).is_some_and(|n| n.supports_action(Action::Increment)));

    let dis08 = build_screen_08_face_transitions_spring(&props, Some(InteractionState::Disabled));
    let dis_tree = build_accesskit_tree(&dis08, &|k: I18nKey| format!("{k:?}"));
    assert!(
        find_a11y(&dis_tree.nodes, 5810).is_some_and(|n| !n.supports_action(Action::Increment))
    );

    let en06 = build_screen_06_face_camera_thresholds(&props, Some(InteractionState::Resting));
    let en_btn_tree = build_accesskit_tree(&en06, &|k: I18nKey| format!("{k:?}"));
    assert!(find_a11y(&en_btn_tree.nodes, 5601).is_some_and(|n| n.supports_action(Action::Click)));

    let dis06 = build_screen_06_face_camera_thresholds(&props, Some(InteractionState::Disabled));
    let dis_btn_tree = build_accesskit_tree(&dis06, &|k: I18nKey| format!("{k:?}"));
    assert!(
        find_a11y(&dis_btn_tree.nodes, 5601).is_some_and(|n| !n.supports_action(Action::Click))
    );
}

#[test]
fn tui_terminal_reports_exact_pipewire_transport_states() {
    let check = |pw_on, mode, exp_pw: &str, exp_tr: &str| {
        let mut props = default_props();
        props.shell.virtual_camera_enabled = pw_on;
        props.telemetry.pipewire_mode = mode;
        let root = build_screen_14_system_telemetry_tui(&props, Some(InteractionState::Resting));
        assert!(find_tui(&root).is_some_and(
            |t| t.header_lines[1].contains(exp_pw) && t.header_lines[2].contains(exp_tr)
        ));
    };
    check(
        true,
        PipeWireTransportMode::DmaBuf,
        "active",
        "DMA-BUF: zero-copy",
    );
    check(
        false,
        PipeWireTransportMode::DmaBuf,
        "idle",
        "Transport: idle",
    );
    check(
        true,
        PipeWireTransportMode::CpuShmRgba,
        "active",
        "Transport: cpu-shm",
    );
    check(
        true,
        PipeWireTransportMode::Disconnected,
        "idle",
        "Transport: idle",
    );
}

#[test]
fn icons_rasterize_empty_contours_and_parse_curves_and_ctrl_reset() {
    assert_eq!(rasterize_contours_alpha(&[], 4), vec![0_u8; 16]);
    assert_eq!(rasterize_contours_alpha(&[], 0), [] as [u8; 0]);

    let vb = SvgViewBox {
        min_x: 0.0,
        min_y: 0.0,
        width: 24.0,
        height: 24.0,
    };
    let c_contours = parse_svg_path_contours("M 2 2 C 4 12 12 12 14 2 S 20 12 22 2 Z", vb);
    assert_eq!(c_contours.len(), 1);
    assert!(c_contours[0].len() > 10);

    let reset_contours = parse_svg_path_contours("M 0 0 Q 10 20 20 0 M 0 0 T 20 0 L 20 10 Z", vb);
    assert_eq!(reset_contours.len(), 2);
    let min_y = reset_contours[1]
        .iter()
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min);
    assert!(min_y >= -1e-5, "M must clear quad ctrl, got min_y={min_y}");
}

#[test]
fn avatar_turntable_and_face_pages_reflect_exact_selection_states() {
    let mut props = default_props();
    props.shell.turntable = TurntableState::Paused;
    let paused = build_screen_02_avatar_library(&props, None);
    assert!(matches!(
        find_layout(&paused, 5210),
        Some(LayoutNode::FloatingToolbar(bar))
            if bar.items[1].icon == IconGlyph::Play
                && bar.items[1].state == InteractionState::Resting
                && bar.items[0].state == InteractionState::Resting
    ));

    props.shell.turntable = TurntableState::Playing05x;
    let playing = build_screen_02_avatar_library(&props, None);
    assert!(matches!(
        find_layout(&playing, 5210),
        Some(LayoutNode::FloatingToolbar(bar))
            if bar.items[0].state == InteractionState::Selected
                && bar.items[1].icon == IconGlyph::Pause
                && bar.items[1].state == InteractionState::Selected
    ));

    let forced = build_screen_02_avatar_library(&props, Some(InteractionState::Hovered));
    assert!(matches!(
        find_layout(&forced, 5210),
        Some(LayoutNode::FloatingToolbar(bar))
            if bar.items[0].state == InteractionState::Hovered
                && bar.items[1].state == InteractionState::Hovered
    ));

    props.tracking.selected_emotion = EmotionPreset::Happy;
    let s08 = build_screen_08_face_transitions_spring(&props, Some(InteractionState::Resting));
    assert!(matches!(find_layout(&s08, 5802), Some(LayoutNode::MaterialChip(c)) if c.selected));
    assert!(matches!(find_layout(&s08, 5803), Some(LayoutNode::MaterialChip(c)) if !c.selected));

    let s06 = build_screen_06_face_camera_thresholds(&props, Some(InteractionState::Resting));
    assert!(
        matches!(find_layout(&s06, 5604), Some(LayoutNode::ExpressionDetectEditTile(t)) if t.is_edit_target)
    );
    assert!(
        matches!(find_layout(&s06, 5605), Some(LayoutNode::ExpressionDetectEditTile(t)) if !t.is_edit_target)
    );
    assert!(
        matches!(find_layout(&s06, 5606), Some(LayoutNode::ExpressionDetectEditTile(t)) if !t.is_edit_target)
    );
    assert!(
        matches!(find_layout(&s06, 5607), Some(LayoutNode::ExpressionDetectEditTile(t)) if !t.is_edit_target)
    );
}

#[test]
fn live_presets_and_props_badges_match_inputs() {
    let mut live_props = default_props();
    live_props.live.active_camera_preset = Some(CameraPresetSlot::Slot1);
    let l1 = build_screen_01_live_studio(&live_props, Some(InteractionState::Resting));
    assert!(matches!(find_layout(&l1, 5102), Some(LayoutNode::MaterialChip(c)) if c.selected));
    assert!(matches!(find_layout(&l1, 5103), Some(LayoutNode::MaterialChip(c)) if !c.selected));
    assert!(matches!(find_layout(&l1, 5105), Some(LayoutNode::MaterialChip(c)) if !c.selected));
    live_props.live.active_camera_preset = Some(CameraPresetSlot::Slot4);
    let l4 = build_screen_01_live_studio(&live_props, Some(InteractionState::Resting));
    assert!(matches!(find_layout(&l4, 5105), Some(LayoutNode::MaterialChip(c)) if c.selected));

    let mut props = default_props();
    props.props_fx.selected_prop_id = "glasses".to_owned();
    props.props_fx.visible_thumbs = [false, true, false, false];
    props.props_fx.local_offset_m = [1e-4, 0.0, 0.0];
    let s12 = build_screen_12_props_anchors(&props, Some(InteractionState::Resting));
    assert!(
        matches!(find_layout(&s12, 6203), Some(LayoutNode::RoundedMediaThumbnail(m)) if m.state == InteractionState::Selected)
    );
    assert!(
        matches!(find_layout(&s12, 6204), Some(LayoutNode::RoundedMediaThumbnail(m)) if m.state == InteractionState::Selected)
    );
    assert!(
        matches!(find_layout(&s12, 6206), Some(LayoutNode::RoundedMediaThumbnail(m)) if m.state == InteractionState::Resting)
    );
    assert!(matches!(find_layout(&s12, 6219), Some(LayoutNode::TelemetryBadge(b)) if !b.active));

    props.props_fx.local_offset_m = [0.01, 0.0, 0.0];
    let s12b = build_screen_12_props_anchors(&props, Some(InteractionState::Resting));
    assert!(matches!(find_layout(&s12b, 6219), Some(LayoutNode::TelemetryBadge(b)) if b.active));
}

#[test]
fn particles_and_system_tui_badges_match_inputs() {
    let mut props = default_props();
    props.props_fx.active_particles = 0;
    let fx_empty = build_screen_13_particle_fx_creator(&props, Some(InteractionState::Resting));
    assert!(
        matches!(find_layout(&fx_empty, 6341), Some(LayoutNode::TelemetryBadge(b)) if !b.active)
    );
    props.props_fx.active_particles = 1;
    let fx_one = build_screen_13_particle_fx_creator(&props, Some(InteractionState::Resting));
    assert!(matches!(find_layout(&fx_one, 6341), Some(LayoutNode::TelemetryBadge(b)) if b.active));

    props.telemetry.frame_time_ms = 0.0;
    props.fps = 50;
    props.shell.virtual_camera_enabled = false;
    props.telemetry.pipewire_mode = PipeWireTransportMode::CpuShmRgba;
    let tui_off = build_screen_14_system_telemetry_tui(&props, Some(InteractionState::Resting));
    assert!(
        matches!(find_layout(&tui_off, 6411), Some(LayoutNode::TelemetryBadge(b)) if b.value_text.contains("20.00ms"))
    );
    assert!(
        matches!(find_layout(&tui_off, 6416), Some(LayoutNode::TelemetryBadge(b)) if !b.active && b.value_text == "SUSPENDED")
    );

    props.telemetry.frame_time_ms = 5.0;
    props.shell.virtual_camera_enabled = true;
    props.telemetry.pipewire_mode = PipeWireTransportMode::Disconnected;
    let tui_on = build_screen_14_system_telemetry_tui(&props, Some(InteractionState::Resting));
    assert!(
        matches!(find_layout(&tui_on, 6411), Some(LayoutNode::TelemetryBadge(b)) if b.value_text.contains("5.00ms"))
    );
    assert!(matches!(find_layout(&tui_on, 6416), Some(LayoutNode::TelemetryBadge(b)) if !b.active));
}

#[test]
fn studio_view_props_from_app_state_sets_sync_and_overshoot_flags() {
    let live = AppState::default();
    let mut staged = AppState::default();
    let shell = RailShellState::default();
    staged.lighting.screen_sync = ScreenColorSync::Off;
    staged.tracking_tuning.transition_damping = 1.0;
    let p_off = StudioViewProps::from_app_state(&live, &staged, &shell, 0);
    assert_eq!(p_off.lighting_source_index, 0);
    assert!(!p_off.spring.allow_overshoot);

    staged.lighting.screen_sync = ScreenColorSync::Active {
        blend: UnitFloat::ONE,
    };
    staged.tracking_tuning.transition_damping = 0.99;
    let p_on = StudioViewProps::from_app_state(&live, &staged, &shell, 0);
    assert_eq!(p_on.lighting_source_index, 1);
    assert!(p_on.spring.allow_overshoot);
}
