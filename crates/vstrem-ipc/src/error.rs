//! Typed error definitions for `vstrem-ipc` codecs, validation, and Unix socket transport.

use thiserror::Error;
use vstrem_domain::DomainError;

/// Error returned by `vstrem-ipc` framing, validation, OSC/MCP translation, or transport.
#[derive(Debug, Error)]
pub enum IpcError {
    /// Wire frame exceeds [`crate::MAX_FRAME_BYTES`].
    #[error("IPC frame size {actual} exceeds limit {limit}")]
    PayloadTooLarge {
        /// Observed frame size in bytes.
        actual: usize,
        /// Maximum permitted frame size in bytes.
        limit: usize,
    },
    /// Wire protocol version does not match [`crate::PROTOCOL_VERSION`].
    #[error("unsupported IPC protocol version {received}, expected {expected}")]
    UnsupportedVersion {
        /// Version advertised by peer.
        received: u32,
        /// Expected protocol version.
        expected: u32,
    },
    /// JSON serialization or deserialization failed.
    #[error("IPC JSON codec error: {0}")]
    Codec(String),
    /// Semantic validation of a command or argument failed.
    #[error("IPC validation error on `{field}`: {reason}")]
    Validation {
        /// Field or parameter name.
        field: &'static str,
        /// Validation failure description.
        reason: String,
    },
    /// Domain invariant validation failed.
    #[error("domain invariant error: {0}")]
    Domain(#[from] DomainError),
    /// OSC packet or message could not be decoded.
    #[error("OSC codec error: {0}")]
    Osc(String),
    /// Unknown MCP tool name or malformed tool arguments.
    #[error("MCP tool error: {0}")]
    Mcp(String),
    /// Underlying Unix socket I/O failure.
    #[error("IPC socket I/O error: {0}")]
    Io(#[from] std::io::Error),
}
