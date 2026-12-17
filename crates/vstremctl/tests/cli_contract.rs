//! CLI argument parsing, formatting, and MCP tool schema tests for `vstremctl`.

use clap::Parser;
use crossterm::event::KeyCode;
use vstrem_domain::AppState;
use vstrem_ipc::{IpcCommand, IpcResponse, RuntimeMetrics};
use vstrem_telemetry::TuiKeyAction;
use vstremctl::cli::Cli;
use vstremctl::cli_map::to_ipc_command;
use vstremctl::format::format_response;
use vstremctl::mcp_server::VstremMcpServer;
use vstremctl::tui_app::map_key_code;

fn parse_to_ipc(args: &[&str]) -> Result<Option<IpcCommand>, String> {
    let cli = Cli::try_parse_from(args).map_err(|e| e.to_string())?;
    to_ipc_command(cli.command)
}

#[test]
fn parses_avatar_status_and_camera_subcommands() -> Result<(), String> {
    assert_eq!(
        parse_to_ipc(&["vstremctl", "avatar", "load", "hero.vrm"])?,
        Some(IpcCommand::AvatarLoad {
            path: "hero.vrm".to_owned()
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "status", "--json"])?,
        Some(IpcCommand::GetStatus)
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "camera", "preset", "3"])?,
        Some(IpcCommand::CameraPreset { slot: 3 })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "camera", "save", "5"])?,
        Some(IpcCommand::CameraSave { slot: 5 })
    );
    assert_eq!(
        parse_to_ipc(&[
            "vstremctl",
            "camera",
            "orbit",
            "--yaw",
            "15",
            "--pitch",
            "-10",
            "--dist",
            "0.25",
        ])?,
        Some(IpcCommand::CameraOrbit {
            yaw_deg: 15.0,
            pitch_deg: -10.0,
            dist_delta_m: 0.25,
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "camera", "fov", "55"])?,
        Some(IpcCommand::CameraFov { degrees: 55.0 })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "camera", "aspect", "9:16"])?,
        Some(IpcCommand::CameraAspect {
            preset: "9:16".to_owned()
        })
    );
    Ok(())
}

#[test]
fn parses_expression_motion_and_wind_subcommands() -> Result<(), String> {
    assert_eq!(
        parse_to_ipc(&["vstremctl", "expression", "set", "happy"])?,
        Some(IpcCommand::ExpressionSet {
            preset: "happy".to_owned(),
            weight: None,
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "expression", "wink", "left"])?,
        Some(IpcCommand::ExpressionWink {
            side: "left".to_owned()
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "expression", "blink", "off"])?,
        Some(IpcCommand::ExpressionBlink { enabled: false })
    );
    Ok(())
}

#[test]
fn parses_motion_and_wind_subcommands() -> Result<(), String> {
    assert_eq!(
        parse_to_ipc(&[
            "vstremctl",
            "motion",
            "breathing",
            "--bpm",
            "16",
            "--amp",
            "0.4"
        ])?,
        Some(IpcCommand::MotionBreathing {
            bpm: 16.0,
            amplitude: 0.4,
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "motion", "recalibrate"])?,
        Some(IpcCommand::MotionRecalibrate)
    );
    assert_eq!(
        parse_to_ipc(&[
            "vstremctl",
            "wind",
            "--on",
            "true",
            "--angle",
            "45",
            "--force",
            "0.6",
            "--gust",
            "0.2",
        ])?,
        Some(IpcCommand::WindSet {
            enabled: true,
            angle_deg: 45.0,
            force: 0.6,
            gust: 0.2,
        })
    );
    Ok(())
}

#[test]
fn parses_light_prop_fx_rig_log_tui_and_mcp_subcommands() -> Result<(), String> {
    assert_eq!(
        parse_to_ipc(&["vstremctl", "light", "ambient", "on", "--intensity", "0.75"])?,
        Some(IpcCommand::LightAmbient {
            enabled: true,
            intensity: Some(0.75),
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "light", "effect", "neon"])?,
        Some(IpcCommand::LightEffect {
            kind: "neon".to_owned()
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "prop", "toggle", "hat"])?,
        Some(IpcCommand::PropToggle {
            id: "hat".to_owned(),
            visible: None,
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "fx", "spawn", "confetti", "--ms", "2000"])?,
        Some(IpcCommand::FxSpawn {
            kind: "confetti".to_owned(),
            ttl_ms: Some(2000),
        })
    );
    assert_eq!(
        parse_to_ipc(&["vstremctl", "fx", "clear"])?,
        Some(IpcCommand::FxClear)
    );
    Ok(())
}

#[test]
fn parses_rig_log_tui_and_mcp_subcommands() -> Result<(), String> {
    assert_eq!(
        parse_to_ipc(&["vstremctl", "rig", "gamepad"])?,
        Some(IpcCommand::RigMode {
            mode: "gamepad".to_owned()
        })
    );
    assert_eq!(
        parse_to_ipc(&[
            "vstremctl",
            "log",
            "level",
            "debug",
            "--target",
            "vstrem_core"
        ])?,
        Some(IpcCommand::LogLevel {
            level: "debug".to_owned(),
            target: Some("vstrem_core".to_owned()),
        })
    );
    assert_eq!(parse_to_ipc(&["vstremctl", "tui"])?, None);
    assert_eq!(parse_to_ipc(&["vstremctl", "top"])?, None);
    assert_eq!(parse_to_ipc(&["vstremctl", "mcp"])?, None);
    Ok(())
}

#[test]
fn formats_responses_maps_keys_and_builds_mcp_tools() -> Result<(), String> {
    let status = IpcResponse::Status {
        state: Box::new(AppState::default()),
        metrics: RuntimeMetrics::default(),
    };
    let text = format_response(&status, false)?;
    assert!(text.contains("avatar=none"));
    let json = format_response(&status, true)?;
    assert!(json.contains("\"status\": \"status\""));

    assert_eq!(map_key_code(KeyCode::Char('q')), Some(TuiKeyAction::Quit));
    assert_eq!(map_key_code(KeyCode::Up), Some(TuiKeyAction::Up));
    assert_eq!(map_key_code(KeyCode::Char('x')), None);

    let tools = VstremMcpServer::build_tools();
    assert_eq!(tools.len(), 23);
    Ok(())
}
