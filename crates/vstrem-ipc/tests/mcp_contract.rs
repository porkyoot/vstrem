//! MCP tool catalog and typed decoder contract tests for `vstrem-ipc`.

use serde_json::{Value, json};
use vstrem_ipc::{IpcCommand, IpcError, MCP_STATE_RESOURCE_URI, mcp_tool_catalog, mcp_tool_to_ipc};

struct McpCase {
    name: &'static str,
    args: Value,
    expected: IpcCommand,
}

fn assert_mcp_cases(cases: &[McpCase]) -> Result<(), IpcError> {
    let catalog = mcp_tool_catalog();
    assert_eq!(MCP_STATE_RESOURCE_URI, "vstrem://state");
    assert_eq!(catalog.len(), 23);
    for case in cases {
        assert!(catalog.iter().any(|spec| spec.name == case.name));
        assert_eq!(mcp_tool_to_ipc(case.name, &case.args)?, case.expected);
    }
    Ok(())
}

#[test]
fn mcp_decoder_covers_avatar_and_camera_tools() -> Result<(), IpcError> {
    let cases = [
        McpCase {
            name: "avatar_load",
            args: json!({"path": "a.vrm"}),
            expected: IpcCommand::AvatarLoad {
                path: "a.vrm".to_owned(),
            },
        },
        McpCase {
            name: "camera_preset",
            args: json!({"slot": 2}),
            expected: IpcCommand::CameraPreset { slot: 2 },
        },
        McpCase {
            name: "camera_save",
            args: json!({"slot": 3}),
            expected: IpcCommand::CameraSave { slot: 3 },
        },
        McpCase {
            name: "camera_orbit",
            args: json!({"yaw_deg": 10.0, "pitch_deg": -5.0, "dist_delta_m": 0.2}),
            expected: IpcCommand::CameraOrbit {
                yaw_deg: 10.0,
                pitch_deg: -5.0,
                dist_delta_m: 0.2,
            },
        },
        McpCase {
            name: "camera_fov",
            args: json!({"degrees": 50.0}),
            expected: IpcCommand::CameraFov { degrees: 50.0 },
        },
        McpCase {
            name: "camera_aspect",
            args: json!({"preset": "16:9"}),
            expected: IpcCommand::CameraAspect {
                preset: "16:9".to_owned(),
            },
        },
    ];
    assert_mcp_cases(&cases)
}

#[test]
fn mcp_decoder_covers_expression_motion_and_wind_tools() -> Result<(), IpcError> {
    let cases = [
        McpCase {
            name: "expression_set",
            args: json!({"preset": "happy", "weight": 0.8}),
            expected: IpcCommand::ExpressionSet {
                preset: "happy".to_owned(),
                weight: Some(0.8),
            },
        },
        McpCase {
            name: "expression_wink",
            args: json!({"side": "left"}),
            expected: IpcCommand::ExpressionWink {
                side: "left".to_owned(),
            },
        },
        McpCase {
            name: "expression_blink",
            args: json!({"enabled": false}),
            expected: IpcCommand::ExpressionBlink { enabled: false },
        },
        McpCase {
            name: "motion_breathing",
            args: json!({"bpm": 14.0, "amplitude": 0.3}),
            expected: IpcCommand::MotionBreathing {
                bpm: 14.0,
                amplitude: 0.3,
            },
        },
        McpCase {
            name: "motion_recalibrate",
            args: json!({}),
            expected: IpcCommand::MotionRecalibrate,
        },
        McpCase {
            name: "wind_set",
            args: json!({"enabled": true, "angle_deg": 30.0, "force": 0.5, "gust": 0.1}),
            expected: IpcCommand::WindSet {
                enabled: true,
                angle_deg: 30.0,
                force: 0.5,
                gust: 0.1,
            },
        },
    ];
    assert_mcp_cases(&cases)
}

#[test]
fn mcp_decoder_covers_lighting_stage_and_error_cases() -> Result<(), IpcError> {
    let cases = [
        McpCase {
            name: "light_ambient",
            args: json!({"enabled": true, "intensity": 0.7}),
            expected: IpcCommand::LightAmbient {
                enabled: true,
                intensity: Some(0.7),
            },
        },
        McpCase {
            name: "light_effect",
            args: json!({"kind": "neon"}),
            expected: IpcCommand::LightEffect {
                kind: "neon".to_owned(),
            },
        },
        McpCase {
            name: "prop_toggle",
            args: json!({"id": "hat", "visible": true}),
            expected: IpcCommand::PropToggle {
                id: "hat".to_owned(),
                visible: Some(true),
            },
        },
        McpCase {
            name: "fx_spawn",
            args: json!({"kind": "sparkles", "ttl_ms": 2500}),
            expected: IpcCommand::FxSpawn {
                kind: "sparkles".to_owned(),
                ttl_ms: Some(2500),
            },
        },
        McpCase {
            name: "fx_clear",
            args: json!({}),
            expected: IpcCommand::FxClear,
        },
        McpCase {
            name: "rig_mode",
            args: json!({"mode": "gamepad"}),
            expected: IpcCommand::RigMode {
                mode: "gamepad".to_owned(),
            },
        },
    ];
    assert_mcp_cases(&cases)
}

#[test]
fn mcp_decoder_rejects_unknown_and_incomplete_calls() {
    assert!(mcp_tool_to_ipc("does_not_exist", &json!({})).is_err());
    assert!(mcp_tool_to_ipc("camera_preset", &json!({})).is_err());
}
