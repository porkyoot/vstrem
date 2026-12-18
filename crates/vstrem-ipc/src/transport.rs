//! Thin async Tokio Unix domain socket client and framing helpers.

use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use super::error::IpcError;
use super::framing::{decode_request, decode_response, encode_request, encode_response};
use super::protocol::{IpcRequest, MAX_FRAME_BYTES};
use super::protocol_responses::IpcResponse;

/// Persistent async Unix domain socket client reusing a single `UnixStream` across requests.
pub struct IpcClient {
    stream: UnixStream,
}

impl IpcClient {
    /// Connects to the `vstrem` Unix domain socket at `socket_path`.
    ///
    /// # Errors
    ///
    /// Returns [`IpcError::Io`] if the socket cannot be opened.
    pub async fn connect(socket_path: &Path) -> Result<Self, IpcError> {
        let stream = UnixStream::connect(socket_path).await?;
        Ok(Self { stream })
    }

    /// Creates an [`IpcClient`] wrapping an already-connected [`UnixStream`].
    #[must_use]
    pub const fn from_stream(stream: UnixStream) -> Self {
        Self { stream }
    }

    /// Sends an [`IpcRequest`] over the persistent connection and awaits its [`IpcResponse`].
    ///
    /// # Errors
    ///
    /// Returns [`IpcError::Io`], [`IpcError::Codec`], or [`IpcError::PayloadTooLarge`].
    pub async fn send(&mut self, request: &IpcRequest) -> Result<IpcResponse, IpcError> {
        let wire = encode_request(request)?;
        self.stream.write_all(&wire).await?;
        self.stream.flush().await?;
        read_response_frame(&mut self.stream).await
    }
}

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
    let mut client = IpcClient::connect(socket_path).await?;
    client.send(request).await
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

    use super::{MAX_FRAME_BYTES, read_bounded_line, read_request_frame, write_response_frame};
    use crate::error::IpcError;
    use crate::framing::encode_request;
    use crate::protocol::{IpcCommand, IpcRequest};
    use crate::protocol_responses::IpcResponse;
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

        let (mut tx1, mut rx1) = UnixStream::pair()?;
        let w1 = tokio::spawn(async move {
            let mut exact = vec![b'x'; MAX_FRAME_BYTES - 1];
            exact.push(b'\n');
            tx1.write_all(&exact).await
        });
        let line = read_bounded_line(&mut rx1).await?;
        assert_eq!(line.len(), MAX_FRAME_BYTES);
        let _ = w1.await;

        let (mut tx2, mut rx2) = UnixStream::pair()?;
        let w2 = tokio::spawn(async move {
            let too_big = vec![b'y'; MAX_FRAME_BYTES + 1];
            let _ = tx2.write_all(&too_big).await;
        });
        let err = read_bounded_line(&mut rx2).await;
        assert!(matches!(err, Err(IpcError::PayloadTooLarge { .. })));
        drop(rx2);
        let _ = w2.await;
        Ok(())
    }

    #[tokio::test]
    async fn persistent_client_sends_multiple_requests_on_same_stream() -> Result<(), IpcError> {
        let (client_stream, mut server) = UnixStream::pair()?;
        let mut client = super::IpcClient::from_stream(client_stream);

        let server_task = tokio::spawn(async move {
            for seq in 1..=2_u64 {
                let req = read_request_frame(&mut server).await?;
                assert_eq!(
                    req.command,
                    IpcCommand::GetTelemetryFeed { since_seq: seq - 1 }
                );
                let resp = IpcResponse::Ack {
                    applied_events: usize::try_from(seq).unwrap_or(0),
                    message: "ok".to_owned(),
                };
                write_response_frame(&mut server, &resp).await?;
            }
            Ok::<(), IpcError>(())
        });

        let r1 = client
            .send(&IpcRequest::new(IpcCommand::GetTelemetryFeed {
                since_seq: 0,
            }))
            .await?;
        let r2 = client
            .send(&IpcRequest::new(IpcCommand::GetTelemetryFeed {
                since_seq: 1,
            }))
            .await?;
        assert!(matches!(
            r1,
            IpcResponse::Ack {
                applied_events: 1,
                ..
            }
        ));
        assert!(matches!(
            r2,
            IpcResponse::Ack {
                applied_events: 2,
                ..
            }
        ));
        server_task
            .await
            .map_err(|e| IpcError::Io(std::io::Error::other(e.to_string())))??;
        Ok(())
    }
}
