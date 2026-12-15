//! Pure ring-buffer, key-reducer, snapshot projection, and headless `TestBackend` TUI tests.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use tui_logger::{TuiWidgetEvent, TuiWidgetState};
use vstrem_domain::{
    AppState, AspectRatioPreset, AvatarAssetPath, CameraPresetSlot, EmotionPreset, OscStatus,
    UnitFloat,
};
use vstrem_telemetry::{
    FrameMetricsRing, SnapshotMetrics, TelemetryPalette, TelemetrySnapshot, TuiDashboardState,
    TuiKeyAction, render_dashboard,
};
use vstrem_tokens::{LabColor, TelemetryTokens};

#[test]
fn frame_metrics_ring_computes_exact_rolling_averages_and_guards_invalid_samples() {
    let mut ring = FrameMetricsRing::new(0);
    assert!(ring.is_empty());
    assert_eq!(ring.len(), 0);
    assert!((ring.average_frame_ms()).abs() < f32::EPSILON);
    assert!((ring.average_fps()).abs() < f32::EPSILON);

    ring.push(f32::NAN);
    ring.push(0.0);
    ring.push(-5.0);
    assert!(ring.is_empty());

    let mut ring3 = FrameMetricsRing::new(3);
    ring3.push(10.0);
    ring3.push(20.0);
    ring3.push(30.0);
    assert_eq!(ring3.len(), 3);
    assert!((ring3.average_frame_ms() - 20.0).abs() < 1e-5);
    assert!((ring3.average_fps() - 50.0).abs() < 1e-4);

    ring3.push(40.0);
    assert_eq!(ring3.len(), 3);
    assert!((ring3.average_frame_ms() - 30.0).abs() < 1e-5);
}

#[test]
fn tui_key_reducer_maps_every_action_deterministically() {
    let mut state = TuiDashboardState::default();
    let expected = [
        (TuiKeyAction::Space, TuiWidgetEvent::SpaceKey),
        (TuiKeyAction::Up, TuiWidgetEvent::UpKey),
        (TuiKeyAction::Down, TuiWidgetEvent::DownKey),
        (TuiKeyAction::Left, TuiWidgetEvent::LeftKey),
        (TuiKeyAction::Right, TuiWidgetEvent::RightKey),
        (TuiKeyAction::Plus, TuiWidgetEvent::PlusKey),
        (TuiKeyAction::Minus, TuiWidgetEvent::MinusKey),
        (TuiKeyAction::ToggleHideOff, TuiWidgetEvent::HideKey),
        (TuiKeyAction::FocusTarget, TuiWidgetEvent::FocusKey),
        (TuiKeyAction::PageUp, TuiWidgetEvent::PrevPageKey),
        (TuiKeyAction::PageDown, TuiWidgetEvent::NextPageKey),
        (TuiKeyAction::Escape, TuiWidgetEvent::EscapeKey),
    ];
    for (action, event) in expected {
        assert_eq!(state.reduce_action(action), Some(event));
    }
    assert_eq!(state.reduce_action(TuiKeyAction::Quit), None);
    assert!(state.should_quit);
}

fn build_populated_snapshot() -> Result<TelemetrySnapshot, Box<dyn std::error::Error>> {
    let mut app = AppState {
        avatar_path: Some(AvatarAssetPath::new("models/kuro.vrm")?),
        ..AppState::default()
    };
    app.motion.osc_status = OscStatus::Receiving { port: 39539 };
    app.camera.active_preset = Some(CameraPresetSlot::Slot3);
    app.camera.aspect_ratio = AspectRatioPreset::Vertical9x16;
    app.expression.emotion = EmotionPreset::Happy;
    app.wind.enabled = true;
    app.wind.speed = UnitFloat::clamped(0.5);
    app.wind.direction_rad = core::f32::consts::FRAC_PI_2;
    app.lighting.ambient_color = LabColor::new(65.0, -12.0, 24.0)?;
    Ok(TelemetrySnapshot::from_app_state(
        &app,
        SnapshotMetrics {
            fps: 60.0,
            frame_time_ms: 16.67,
            pipewire_active: true,
            ipc_commands_total: 12,
        },
    ))
}

#[test]
fn renders_solarized_dashboard_header_and_smart_logger_headlessly()
-> Result<(), Box<dyn std::error::Error>> {
    let snapshot = build_populated_snapshot()?;
    assert_eq!(snapshot.avatar_label, "kuro.vrm");
    assert_eq!(snapshot.osc_label, "rx:39539");
    assert_eq!(snapshot.camera_preset_label, "P3");
    assert_eq!(snapshot.aspect_label, "9:16");
    assert_eq!(snapshot.emotion_label, "happy");
    assert_eq!(snapshot.wind_label, "50%@90deg");

    let palette = TelemetryPalette::from_tokens(&TelemetryTokens::solarized_dark());
    let logger_state = TuiWidgetState::new();
    let mut terminal = Terminal::new(TestBackend::new(110, 20))?;
    terminal.draw(|frame| render_dashboard(frame, &palette, &snapshot, &logger_state))?;

    let buf = terminal.backend().buffer();
    let rendered: String = buf
        .content
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect();
    for needle in [
        "kuro.vrm",
        "60.0",
        "rx:39539",
        "active",
        "P3 (9:16)",
        "happy",
        "50%@90deg",
        "L*=65.0",
    ] {
        assert!(rendered.contains(needle));
    }
    Ok(())
}
