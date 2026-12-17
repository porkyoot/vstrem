//! Pure newline-delimited JSON framing for [`IpcRequest`] and [`IpcResponse`].

use serde::Serialize;

use super::error::IpcError;
use super::protocol::{IpcRequest, MAX_FRAME_BYTES, PROTOCOL_VERSION};
use super::protocol_responses::IpcResponse;

/// Encodes an [`IpcRequest`] as a single newline-terminated JSON frame.
///
/// # Errors
///
/// Returns [`IpcError::Codec`] on serialization failure or [`IpcError::PayloadTooLarge`]
/// if the serialized frame exceeds [`MAX_FRAME_BYTES`].
pub fn encode_request(req: &IpcRequest) -> Result<Vec<u8>, IpcError> {
    encode_json_line(req)
}

/// Decodes a JSON frame into a validated [`IpcRequest`].
///
/// # Errors
///
/// Returns [`IpcError::PayloadTooLarge`], [`IpcError::Codec`], or
/// [`IpcError::UnsupportedVersion`].
pub fn decode_request(bytes: &[u8]) -> Result<IpcRequest, IpcError> {
    check_frame_len(bytes.len())?;
    let req: IpcRequest =
        serde_json::from_slice(bytes).map_err(|err| IpcError::Codec(err.to_string()))?;
    if req.version != PROTOCOL_VERSION {
        return Err(IpcError::UnsupportedVersion {
            received: req.version,
            expected: PROTOCOL_VERSION,
        });
    }
    Ok(req)
}

/// Encodes an [`IpcResponse`] as a single newline-terminated JSON frame.
///
/// # Errors
///
/// Returns [`IpcError::Codec`] or [`IpcError::PayloadTooLarge`].
pub fn encode_response(resp: &IpcResponse) -> Result<Vec<u8>, IpcError> {
    encode_json_line(resp)
}

/// Decodes a JSON frame into an [`IpcResponse`].
///
/// # Errors
///
/// Returns [`IpcError::PayloadTooLarge`] or [`IpcError::Codec`].
pub fn decode_response(bytes: &[u8]) -> Result<IpcResponse, IpcError> {
    check_frame_len(bytes.len())?;
    serde_json::from_slice(bytes).map_err(|err| IpcError::Codec(err.to_string()))
}

const fn check_frame_len(actual: usize) -> Result<(), IpcError> {
    if actual > MAX_FRAME_BYTES {
        return Err(IpcError::PayloadTooLarge {
            actual,
            limit: MAX_FRAME_BYTES,
        });
    }
    Ok(())
}

fn encode_json_line<T: Serialize>(value: &T) -> Result<Vec<u8>, IpcError> {
    let mut bytes = serde_json::to_vec(value).map_err(|err| IpcError::Codec(err.to_string()))?;
    bytes.push(b'\n');
    check_frame_len(bytes.len())?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::{
        IpcError, IpcRequest, IpcResponse, MAX_FRAME_BYTES, PROTOCOL_VERSION, decode_request,
        decode_response, encode_request, encode_response,
    };
    use crate::protocol::IpcCommand;

    #[test]
    fn encodes_and_decodes_frames_with_version_and_size_checks() -> Result<(), IpcError> {
        let req = IpcRequest::new(IpcCommand::FxClear);
        let wire = encode_request(&req)?;
        assert_eq!(decode_request(&wire)?, req);

        let bad_ver = encode_request(&IpcRequest {
            version: PROTOCOL_VERSION + 1,
            command: IpcCommand::FxClear,
        })?;
        assert!(matches!(
            decode_request(&bad_ver),
            Err(IpcError::UnsupportedVersion { .. })
        ));
        assert!(matches!(
            decode_request(&vec![b'x'; MAX_FRAME_BYTES + 1]),
            Err(IpcError::PayloadTooLarge { .. })
        ));
        assert!(matches!(
            decode_request(&vec![b' '; MAX_FRAME_BYTES]),
            Err(IpcError::Codec(_))
        ));

        let resp = IpcResponse::Ack {
            applied_events: 1,
            message: "ok".to_owned(),
        };
        let resp_wire = encode_response(&resp)?;
        assert_eq!(decode_response(&resp_wire)?, resp);
        Ok(())
    }
}
