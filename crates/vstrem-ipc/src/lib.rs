//! Typed Unix socket JSON-RPC, OSC, and MCP protocol contracts for `vstrem`.

mod camd_debug;
mod camd_debug_io;
mod error;
mod framing;
mod mcp;
mod mcp_decode;
mod osc;
mod protocol;
mod protocol_responses;
mod socket;
mod translate;
mod translate_parsers;
mod translate_stage;
mod translate_tracking;
mod transport;

pub use camd_debug::{
    CAMD_DEBUG_MAGIC, CamdDebugFrame, CamdDebugMeta, MAX_CAMD_DEBUG_FRAME_BYTES,
    decode_camd_debug_frame, encode_camd_debug_frame,
};
pub use camd_debug_io::{read_camd_debug_frame, write_camd_debug_frame};
pub use error::IpcError;
pub use framing::{decode_request, decode_response, encode_request, encode_response};
pub use mcp::{MCP_STATE_RESOURCE_URI, McpToolSpec, mcp_tool_catalog};
pub use mcp_decode::mcp_tool_to_ipc;
pub use osc::{
    DEFAULT_OSC_PORT, decode_osc_bytes, decode_osc_message, decode_osc_packet, decode_vmc_bytes,
    decode_vmc_message, decode_vmc_osc_packet, decode_vmc_packet, decode_vrcft_and_vmc_packet,
    decode_vrcft_v2_message, encode_osc_message, encode_vmc_frame, encode_vmc_frame_bytes,
    parse_vrcft_v2_param,
};
pub use protocol::{IpcCommand, IpcRequest, MAX_FRAME_BYTES, PROTOCOL_VERSION};
pub use protocol_responses::{IpcResponse, RuntimeMetrics, TelemetryLogEntry};
pub use socket::{
    CAMD_DEBUG_SOCKET_FILENAME, SOCKET_FILENAME, default_camd_debug_socket_path,
    default_socket_path, prepare_unix_socket_path, resolve_camd_debug_socket_path,
    resolve_socket_path,
};
pub use translate::{TranslatedCommand, translate_command};
pub use translate_parsers::{
    parse_aspect_ratio, parse_camera_slot, parse_emotion, parse_fx_kind, parse_light_effect,
    parse_log_level, parse_rig_mode, parse_wink,
};
pub use translate_tracking::parse_tracking_profile;
pub use transport::{IpcClient, read_request_frame, send_request, write_response_frame};
