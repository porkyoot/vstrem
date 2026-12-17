//! Pure Model Context Protocol (MCP) resource URI and typed tool catalog.

use serde_json::{Map, Value, json};

/// Canonical MCP resource URI exposing the live deterministic `vstrem` state JSON.
pub const MCP_STATE_RESOURCE_URI: &str = "vstrem://state";

/// Static specification of an MCP tool exposed by `vstremctl mcp`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpToolSpec {
    /// Tool name exposed over MCP `tools/list`.
    pub name: &'static str,
    /// Concise machine-oriented description.
    pub description: &'static str,
    /// JSON Schema (`type: "object"`) describing tool parameters.
    pub input_schema: Value,
}

struct ToolSchemaDef {
    name: &'static str,
    description: &'static str,
    props: &'static [(&'static str, &'static str)],
    required: &'static [&'static str],
}

const TOOL_DEFS: &[ToolSchemaDef] = &[
    ToolSchemaDef {
        name: "avatar_load",
        description: "Load a .vrm avatar model from disk",
        props: &[("path", "string")],
        required: &["path"],
    },
    ToolSchemaDef {
        name: "camera_preset",
        description: "Recall a saved camera preset slot (1..8)",
        props: &[("slot", "integer")],
        required: &["slot"],
    },
    ToolSchemaDef {
        name: "camera_save",
        description: "Save the current camera pose to slot (1..8)",
        props: &[("slot", "integer")],
        required: &["slot"],
    },
    ToolSchemaDef {
        name: "camera_orbit",
        description: "Orbit camera by yaw/pitch degrees and optional distance delta",
        props: &[
            ("yaw_deg", "number"),
            ("pitch_deg", "number"),
            ("dist_delta_m", "number"),
        ],
        required: &["yaw_deg", "pitch_deg"],
    },
    ToolSchemaDef {
        name: "camera_fov",
        description: "Set camera vertical FOV in degrees (10..120)",
        props: &[("degrees", "number")],
        required: &["degrees"],
    },
    ToolSchemaDef {
        name: "camera_aspect",
        description: "Set framing aspect ratio (16:9, 9:16, 1:1, 4:3)",
        props: &[("preset", "string")],
        required: &["preset"],
    },
    ToolSchemaDef {
        name: "expression_set",
        description: "Set VRM emotion preset and optional weight (0..1)",
        props: &[("preset", "string"), ("weight", "number")],
        required: &["preset"],
    },
    ToolSchemaDef {
        name: "expression_wink",
        description: "Trigger or clear a manual wink (left, right, none)",
        props: &[("side", "string")],
        required: &["side"],
    },
    ToolSchemaDef {
        name: "expression_blink",
        description: "Enable or disable deterministic auto-blink",
        props: &[("enabled", "boolean")],
        required: &["enabled"],
    },
    ToolSchemaDef {
        name: "motion_breathing",
        description: "Configure procedural breathing BPM and amplitude (0..1)",
        props: &[("bpm", "number"), ("amplitude", "number")],
        required: &["bpm", "amplitude"],
    },
    ToolSchemaDef {
        name: "motion_recalibrate",
        description: "Recalibrate 6DoF avatar pose to neutral identity",
        props: &[],
        required: &[],
    },
    ToolSchemaDef {
        name: "recalibrate_tracking",
        description: "Capture current live face/OSC tracking pose as the neutral reference offset",
        props: &[],
        required: &[],
    },
    ToolSchemaDef {
        name: "tracking_profile",
        description: "Select biological face-tracking dynamics profile (lifelike, raw, cinematic)",
        props: &[("profile", "string")],
        required: &["profile"],
    },
    ToolSchemaDef {
        name: "tracking_saccades",
        description: "Enable or disable deterministic physiological micro-saccades",
        props: &[("enabled", "boolean")],
        required: &["enabled"],
    },
    ToolSchemaDef {
        name: "tracking_eyelid_coupling",
        description: "Set eyelid-follows-gaze coupling strength (0..1)",
        props: &[("weight", "number")],
        required: &["weight"],
    },
    ToolSchemaDef {
        name: "tracking_status",
        description: "Query active face-tracking protocol, avatar rig capability, and channels",
        props: &[],
        required: &[],
    },
    ToolSchemaDef {
        name: "wind_set",
        description: "Configure directional wind and gust turbulence",
        props: &[
            ("enabled", "boolean"),
            ("angle_deg", "number"),
            ("force", "number"),
            ("gust", "number"),
        ],
        required: &["enabled", "angle_deg", "force", "gust"],
    },
    ToolSchemaDef {
        name: "light_ambient",
        description: "Toggle CIELAB ambient screen-color sync and optional intensity",
        props: &[("enabled", "boolean"), ("intensity", "number")],
        required: &["enabled"],
    },
    ToolSchemaDef {
        name: "light_effect",
        description: "Trigger a timed CIELAB lighting effect (flash, neon)",
        props: &[("kind", "string")],
        required: &["kind"],
    },
    ToolSchemaDef {
        name: "prop_toggle",
        description: "Toggle visibility of an attached 3D prop by ID",
        props: &[("id", "string"), ("visible", "boolean")],
        required: &["id"],
    },
    ToolSchemaDef {
        name: "fx_spawn",
        description: "Spawn a Stage FX alert (confetti, hearts, sparkles)",
        props: &[("kind", "string"), ("ttl_ms", "integer")],
        required: &["kind"],
    },
    ToolSchemaDef {
        name: "fx_clear",
        description: "Clear all active autonomous Stage FX alerts",
        props: &[],
        required: &[],
    },
    ToolSchemaDef {
        name: "rig_mode",
        description: "Select peripheral rig mode (auto, gamepad, kbm, none)",
        props: &[("mode", "string")],
        required: &["mode"],
    },
];

/// Returns the complete catalog of strongly typed `vstrem` MCP tools.
#[must_use]
pub fn mcp_tool_catalog() -> Vec<McpToolSpec> {
    TOOL_DEFS
        .iter()
        .map(|def| {
            let mut props = Map::new();
            for (field, ty) in def.props {
                props.insert((*field).to_owned(), json!({ "type": ty }));
            }
            let input_schema = if def.required.is_empty() {
                json!({ "type": "object", "properties": props })
            } else {
                json!({ "type": "object", "properties": props, "required": def.required })
            };
            McpToolSpec {
                name: def.name,
                description: def.description,
                input_schema,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{MCP_STATE_RESOURCE_URI, mcp_tool_catalog};

    #[test]
    fn catalog_contains_23_unique_tools_and_state_uri() {
        assert_eq!(MCP_STATE_RESOURCE_URI, "vstrem://state");
        let tools = mcp_tool_catalog();
        assert_eq!(tools.len(), 23);
        assert!(tools.iter().all(|t| t.input_schema["type"] == "object"));
    }
}
