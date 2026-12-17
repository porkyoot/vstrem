//! Pure typed decoder mapping MCP `tools/call` payloads into [`IpcCommand`].

use serde_json::{Map, Value};

use super::error::IpcError;
use super::protocol::IpcCommand;

/// Translates an MCP `tools/call` invocation `(name, arguments)` into a typed [`IpcCommand`].
///
/// Because [`IpcCommand`] uses `#[serde(tag = "type", rename_all = "snake_case")]`,
/// every MCP tool name maps directly onto its tagged `IpcCommand` schema.
///
/// # Errors
///
/// Returns [`IpcError::Mcp`] if the tool name is unknown or arguments do not match its schema.
pub fn mcp_tool_to_ipc(name: &str, args: &Value) -> Result<IpcCommand, IpcError> {
    if name == "get_status" || name == "log_level" {
        return Err(IpcError::Mcp(format!("unknown MCP tool `{name}`")));
    }
    let mut obj = match args {
        Value::Object(map) => map.clone(),
        Value::Null => Map::new(),
        _ => {
            return Err(IpcError::Mcp(
                "MCP tool arguments must be a JSON object".to_owned(),
            ));
        }
    };
    if name == "recalibrate_tracking" {
        return Ok(IpcCommand::MotionRecalibrate);
    }
    if name == "camera_orbit" && !obj.contains_key("dist_delta_m") {
        obj.insert("dist_delta_m".to_owned(), Value::from(0.0));
    }
    obj.insert("type".to_owned(), Value::String(name.to_owned()));
    serde_json::from_value(Value::Object(obj)).map_err(|err| IpcError::Mcp(err.to_string()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::mcp_tool_to_ipc;
    use crate::error::IpcError;
    use crate::protocol::IpcCommand;

    #[test]
    fn decodes_valid_tools_defaults_orbit_dist_and_rejects_unknown() -> Result<(), IpcError> {
        assert_eq!(
            mcp_tool_to_ipc("camera_orbit", &json!({"yaw_deg": 10.0, "pitch_deg": -5.0}))?,
            IpcCommand::CameraOrbit {
                yaw_deg: 10.0,
                pitch_deg: -5.0,
                dist_delta_m: 0.0,
            }
        );
        assert_eq!(
            mcp_tool_to_ipc("fx_clear", &json!(null))?,
            IpcCommand::FxClear
        );
        assert!(mcp_tool_to_ipc("get_status", &json!({})).is_err());
        assert!(mcp_tool_to_ipc("log_level", &json!({"level": "info"})).is_err());
        assert!(mcp_tool_to_ipc("unknown", &json!({})).is_err());
        assert!(mcp_tool_to_ipc("fx_clear", &json!(42)).is_err());
        Ok(())
    }
}
