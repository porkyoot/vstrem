//! End-to-end integration tests: `vstremctl` (CLI + MCP) <-> `vstrem` headless actor over Unix socket.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use clap::Parser;
use serde_json::json;
use tokio::sync::watch;
use vstrem::server::run_ipc_server;
use vstrem_adapters::build_synthetic_vrm_glb;
use vstrem_domain::{
    AppState, AspectRatioPreset, AutoBlinkMode, AvatarAssetPath, CameraPresetSlot, EmotionPreset,
    PeripheralMode, ScreenColorSync, WinkState,
};
use vstrem_ipc::{
    IpcCommand, IpcRequest, IpcResponse, MCP_STATE_RESOURCE_URI, RuntimeMetrics, send_request,
};
use vstrem_telemetry::{LogLevel, OutputMode, TelemetryConfig, build_subscriber};
use vstremctl::cli::Cli;
use vstremctl::cli_map::to_ipc_command;
use vstremctl::mcp_server::VstremMcpServer;

fn unique_socket_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let pid = std::process::id();
    PathBuf::from(format!("/tmp/vstrem-e2e-{label}-{pid}-{nanos}.sock"))
}

async fn wait_for_socket(path: &Path) -> Result<(), String> {
    for _ in 0..50 {
        if path.exists() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    Err("timed out waiting for Unix IPC socket".to_owned())
}

async fn send_cli(path: &Path, argv: &[&str]) -> Result<IpcResponse, String> {
    let cli = Cli::try_parse_from(argv).map_err(|e| e.to_string())?;
    let cmd =
        to_ipc_command(cli.command)?.ok_or_else(|| "expected one-shot IPC command".to_owned())?;
    send_request(path, &IpcRequest::new(cmd))
        .await
        .map_err(|e| e.to_string())
}

async fn run_camera_and_avatar_sequence(socket_path: &Path, vrm_path: &str) -> Result<(), String> {
    for argv in [
        &["vstremctl", "avatar", "load", vrm_path][..],
        &[
            "vstremctl",
            "camera",
            "orbit",
            "--yaw",
            "30",
            "--pitch",
            "-10",
            "--dist",
            "0.4",
        ],
        &["vstremctl", "camera", "fov", "60"],
        &["vstremctl", "camera", "save", "2"],
        &["vstremctl", "camera", "preset", "2"],
        &["vstremctl", "camera", "aspect", "9:16"],
    ] {
        assert!(matches!(
            send_cli(socket_path, argv).await?,
            IpcResponse::Ack { .. }
        ));
    }
    Ok(())
}

async fn run_scene_and_ops_sequence(socket_path: &Path) -> Result<(), String> {
    for argv in [
        &["vstremctl", "expression", "set", "happy"][..],
        &["vstremctl", "expression", "wink", "right"],
        &["vstremctl", "expression", "blink", "off"],
        &[
            "vstremctl",
            "motion",
            "breathing",
            "--bpm",
            "18",
            "--amp",
            "0.5",
        ],
        &["vstremctl", "motion", "recalibrate"],
        &[
            "vstremctl",
            "wind",
            "--on",
            "true",
            "--angle",
            "45",
            "--force",
            "0.7",
            "--gust",
            "0.3",
        ],
        &["vstremctl", "light", "ambient", "on", "--intensity", "0.8"],
        &["vstremctl", "light", "effect", "neon"],
        &["vstremctl", "prop", "toggle", "coffee_mug"],
        &["vstremctl", "fx", "spawn", "confetti", "--ms", "5000"],
        &["vstremctl", "rig", "gamepad"],
        &[
            "vstremctl",
            "log",
            "level",
            "debug",
            "--target",
            "vstrem_core",
        ],
    ] {
        assert!(matches!(
            send_cli(socket_path, argv).await?,
            IpcResponse::Ack { .. }
        ));
    }
    Ok(())
}

fn assert_expected_state(state: &AppState, metrics: RuntimeMetrics, vrm_path: &str) {
    assert_eq!(
        state.avatar_path.as_ref().map(AvatarAssetPath::as_str),
        Some(vrm_path)
    );
    assert_eq!(state.camera.active_preset, Some(CameraPresetSlot::Slot2));
    assert!((state.camera.fov.get() - 60.0).abs() < 1e-4);
    assert_eq!(state.camera.aspect_ratio, AspectRatioPreset::Vertical9x16);
    assert_eq!(state.expression.emotion, EmotionPreset::Happy);
    assert_eq!(state.expression.wink, WinkState::Right);
    assert_eq!(state.expression.auto_blink, AutoBlinkMode::Disabled);
    assert!((state.motion.breathing_rate_hz - 0.3).abs() < 1e-4);
    assert!(state.wind.enabled);
    assert!(matches!(
        state.lighting.screen_sync,
        ScreenColorSync::Active { blend } if (blend.get() - 0.8).abs() < 1e-4
    ));
    assert_eq!(state.lighting.active_flashes.len(), 1);
    assert!(
        state
            .props
            .props
            .get("coffee_mug")
            .is_some_and(|p| p.visible)
    );
    assert_eq!(state.stage_fx.active.len(), 1);
    assert_eq!(state.peripheral_rig.mode, PeripheralMode::Gamepad);
    assert!(metrics.ipc_commands_total >= 18);
}

fn prepare_temp_vrm_file() -> Result<(PathBuf, String), String> {
    let vrm_file = PathBuf::from(format!("/tmp/vstrem-e2e-{}.vrm", std::process::id()));
    std::fs::write(&vrm_file, build_synthetic_vrm_glb()).map_err(|e| e.to_string())?;
    let vrm_path_str = vrm_file.to_string_lossy().into_owned();
    Ok((vrm_file, vrm_path_str))
}

async fn verify_mcp_fx_clear(socket_path: &Path) -> Result<(), String> {
    let mcp = VstremMcpServer::new(socket_path.to_path_buf());
    let resource = mcp
        .read_state_resource(MCP_STATE_RESOURCE_URI)
        .await
        .map_err(|e| e.to_string())?;
    assert_eq!(resource.contents.len(), 1);
    let tool_res = mcp
        .execute_tool("fx_clear", &json!({}))
        .await
        .map_err(|e| e.to_string())?;
    assert_ne!(tool_res.is_error, Some(true));

    let IpcResponse::Status {
        state: after_mcp, ..
    } = send_request(socket_path, &IpcRequest::new(IpcCommand::GetStatus))
        .await
        .map_err(|e| e.to_string())?
    else {
        return Err("expected Status response after MCP fx_clear".to_owned());
    };
    assert_eq!(after_mcp.stage_fx.active.len(), 0);
    Ok(())
}

#[tokio::test]
async fn end_to_end_cli_and_mcp_control_headless_vstrem_actor() -> Result<(), String> {
    let socket_path = unique_socket_path("full");
    let config = TelemetryConfig::new(LogLevel::Info, OutputMode::ConsoleOnly);
    let (_dispatch, reload_handle) = build_subscriber(&config).map_err(|e| e.to_string())?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let server_socket = socket_path.clone();
    let server_reload = reload_handle.clone();
    let server_task = tokio::spawn(async move {
        run_ipc_server(&server_socket, Some(server_reload), shutdown_rx).await
    });

    wait_for_socket(&socket_path).await?;
    let (vrm_file, vrm_path_str) = prepare_temp_vrm_file()?;
    let missing_res = send_cli(
        &socket_path,
        &["vstremctl", "avatar", "load", "/tmp/nonexistent_vstrem.vrm"],
    )
    .await?;
    assert!(matches!(missing_res, IpcResponse::Error { .. }));

    run_camera_and_avatar_sequence(&socket_path, &vrm_path_str).await?;
    run_scene_and_ops_sequence(&socket_path).await?;

    let spec = reload_handle.current_spec().map_err(|e| e.to_string())?;
    assert!(spec.to_directive_string().contains("vstrem_core=debug"));

    let IpcResponse::Status { state, metrics } =
        send_request(&socket_path, &IpcRequest::new(IpcCommand::GetStatus))
            .await
            .map_err(|e| e.to_string())?
    else {
        return Err("expected Status response".to_owned());
    };
    assert_expected_state(&state, metrics, &vrm_path_str);
    std::fs::remove_file(&vrm_file).map_err(|e| e.to_string())?;

    verify_mcp_fx_clear(&socket_path).await?;
    shutdown_tx.send(true).map_err(|e| e.to_string())?;
    server_task
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    Ok(())
}
