//! Thin async Tokio Unix domain socket client and framing helpers.

use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use super::error::IpcError;
use super::framing::{decode_request, decode_response, encode_request, encode_response};
use super::protocol::{IpcRequest, IpcResponse, MAX_FRAME_BYTES};

/// Sends a single [`IpcRequest`] over the Unix domain socket at `socket_path`
/// and awaits the daemon's [`IpcResponse`].
///
/// # Errors
///
/// Returns [`IpcError::Io`], [`IpcError::Codec`], or [`IpcError::PayloadTooLarge`].
pub async fn send_request(
    socket_path: &Path,
    request: &IpcRequest,
) -> Result<IpcResponse, IpcError> {
    let mut stream = UnixStream::connect(socket_path).await?;
    let wire = encode_request(request)?;
    stream.write_all(&wire).await?;
    stream.flush().await?;
    read_response_frame(&mut stream).await
}

/// Reads and decodes a single newline-delimited [`IpcRequest`] frame from `stream`.
///
/// # Errors
///
/// Returns [`IpcError::Io`], [`IpcError::PayloadTooLarge`], [`IpcError::Codec`],
/// or [`IpcError::UnsupportedVersion`].
pub async fn read_request_frame(stream: &mut UnixStream) -> Result<IpcRequest, IpcError> {
    let line = read_bounded_line(stream).await?;
    decode_request(&line)
}

/// Encodes and writes a single newline-delimited [`IpcResponse`] frame to `stream`.
///
/// # Errors
///
/// Returns [`IpcError::Codec`], [`IpcError::PayloadTooLarge`], or [`IpcError::Io`].
pub async fn write_response_frame(
    stream: &mut UnixStream,
    response: &IpcResponse,
) -> Result<(), IpcError> {
    let wire = encode_response(response)?;
    stream.write_all(&wire).await?;
    stream.flush().await?;
    Ok(())
}

async fn read_response_frame(stream: &mut UnixStream) -> Result<IpcResponse, IpcError> {
    let line = read_bounded_line(stream).await?;
    decode_response(&line)
}

async fn read_bounded_line(stream: &mut UnixStream) -> Result<Vec<u8>, IpcError> {
    let limit = u64::try_from(MAX_FRAME_BYTES + 1).unwrap_or(u64::MAX);
    let mut reader = BufReader::new(stream.take(limit));
    let mut buf = Vec::new();
    let n = reader.read_until(b'\n', &mut buf).await?;
    if n == 0 {
        return Err(IpcError::Io(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "IPC peer closed connection before sending a frame",
        )));
    }
    if buf.len() > MAX_FRAME_BYTES {
        return Err(IpcError::PayloadTooLarge {
            actual: buf.len(),
            limit: MAX_FRAME_BYTES,
        });
    }
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use tokio::net::UnixStream;

    use super::{read_request_frame, write_response_frame};
    use crate::error::IpcError;
    use crate::framing::encode_request;
    use crate::protocol::{IpcCommand, IpcRequest, IpcResponse};
    use tokio::io::AsyncWriteExt;

    #[tokio::test]
    async fn round_trips_request_and_response_over_unix_pair() -> Result<(), IpcError> {
        let (mut client, mut server) = UnixStream::pair()?;
        let req = IpcRequest::new(IpcCommand::GetStatus);
        client.write_all(&encode_request(&req)?).await?;
        client.shutdown().await?;
        let decoded = read_request_frame(&mut server).await?;
        assert_eq!(decoded, req);

        let resp = IpcResponse::Ack {
            applied_events: 0,
            message: "ok".to_owned(),
        };
        write_response_frame(&mut server, &resp).await?;
        Ok(())
    }
}
