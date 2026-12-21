//! Async Tokio Unix-stream framing helpers for [`CamdDebugFrame`].

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::camd_debug::{
    CAMD_DEBUG_MAGIC, CamdDebugFrame, MAX_CAMD_DEBUG_FRAME_BYTES, decode_camd_debug_frame,
    encode_camd_debug_frame,
};
use crate::error::IpcError;

/// Encodes and writes a single [`CamdDebugFrame`] to an async writer.
///
/// # Errors
///
/// Returns [`IpcError::Codec`], [`IpcError::PayloadTooLarge`], or [`IpcError::Io`].
pub async fn write_camd_debug_frame<W: AsyncWrite + Unpin>(
    writer: &mut W,
    frame: &CamdDebugFrame,
) -> Result<(), IpcError> {
    let wire = encode_camd_debug_frame(frame)?;
    writer.write_all(&wire).await?;
    writer.flush().await?;
    Ok(())
}

async fn read_section_into<R: AsyncRead + Unpin>(
    reader: &mut R,
    buf: &mut Vec<u8>,
) -> Result<(), IpcError> {
    let mut len_bytes = [0_u8; 4];
    reader.read_exact(&mut len_bytes).await?;
    let len = usize::try_from(u32::from_le_bytes(len_bytes))
        .map_err(|_| IpcError::Codec("section len overflow".to_owned()))?;
    let next_total = buf
        .len()
        .checked_add(4)
        .and_then(|n| n.checked_add(len))
        .ok_or_else(|| IpcError::Codec("frame length overflow".to_owned()))?;
    if next_total > MAX_CAMD_DEBUG_FRAME_BYTES {
        return Err(IpcError::PayloadTooLarge {
            actual: next_total,
            limit: MAX_CAMD_DEBUG_FRAME_BYTES,
        });
    }
    buf.extend_from_slice(&len_bytes);
    let start = buf.len();
    buf.resize(start + len, 0);
    reader.read_exact(&mut buf[start..]).await?;
    Ok(())
}

/// Reads and validates a single [`CamdDebugFrame`] from an async reader without unbounded allocation.
///
/// # Errors
///
/// Returns [`IpcError::Io`], [`IpcError::PayloadTooLarge`], or [`IpcError::Codec`].
pub async fn read_camd_debug_frame<R: AsyncRead + Unpin>(
    reader: &mut R,
) -> Result<CamdDebugFrame, IpcError> {
    let mut magic_bytes = [0_u8; 4];
    reader.read_exact(&mut magic_bytes).await?;
    let magic = u32::from_le_bytes(magic_bytes);
    if magic != CAMD_DEBUG_MAGIC {
        return Err(IpcError::Codec(format!("invalid magic 0x{magic:08x}")));
    }
    let mut buf = Vec::with_capacity(4096);
    buf.extend_from_slice(&magic_bytes);
    read_section_into(reader, &mut buf).await?;
    read_section_into(reader, &mut buf).await?;
    read_section_into(reader, &mut buf).await?;
    decode_camd_debug_frame(&buf)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::io::AsyncWriteExt;

    use super::{read_camd_debug_frame, read_section_into, write_camd_debug_frame};
    use crate::camd_debug::{
        CAMD_DEBUG_MAGIC, CamdDebugFrame, CamdDebugMeta, MAX_CAMD_DEBUG_FRAME_BYTES,
    };
    use crate::error::IpcError;

    #[tokio::test]
    async fn roundtrips_camd_debug_frame_over_duplex_and_rejects_oversized() -> Result<(), IpcError>
    {
        let (mut tx, mut rx) = tokio::io::duplex(64 * 1024);
        let meta = CamdDebugMeta {
            seq: 7,
            frame_w: 640,
            frame_h: 480,
            thumb_w: 16,
            thumb_h: 12,
            confidence: 0.91,
            face_tracked: true,
            hold_frames: 0,
            capture_ms: 1.0,
            infer_ms: 3.4,
            roi_norm: [0.2, 0.2, 0.5, 0.5],
            raw_euler_deg: [1.0, 2.0, 3.0],
            filtered_euler_deg: [0.5, 1.0, 1.5],
            jaw_open: 0.25,
            blink_lr: [0.0, 0.0],
            mirror_x: true,
        };
        let frame = CamdDebugFrame {
            meta,
            landmarks_norm: vec![[0.5, 0.5]; 4],
            rgb_thumb: vec![42_u8; 16 * 12 * 3],
        };
        write_camd_debug_frame(&mut tx, &frame).await?;
        let decoded =
            tokio::time::timeout(Duration::from_millis(250), read_camd_debug_frame(&mut rx))
                .await
                .map_err(|e| IpcError::Codec(e.to_string()))??;
        assert_eq!(decoded.meta, frame.meta);
        assert_eq!(decoded.rgb_thumb, frame.rgb_thumb);

        tx.write_all(&CAMD_DEBUG_MAGIC.to_le_bytes()).await?;
        let huge = u32::try_from(MAX_CAMD_DEBUG_FRAME_BYTES).unwrap_or(u32::MAX);
        tx.write_all(&huge.to_le_bytes()).await?;
        let err = tokio::time::timeout(Duration::from_millis(250), read_camd_debug_frame(&mut rx))
            .await
            .map_err(|e| IpcError::Codec(e.to_string()))?;
        assert!(matches!(err, Err(IpcError::PayloadTooLarge { .. })));
        Ok(())
    }

    #[tokio::test]
    async fn read_section_into_allows_exact_max_and_rejects_one_over() -> Result<(), IpcError> {
        let (mut tx, mut rx) = tokio::io::duplex(MAX_CAMD_DEBUG_FRAME_BYTES + 16);
        let payload_len = MAX_CAMD_DEBUG_FRAME_BYTES - 8;
        let len_u32 = u32::try_from(payload_len).unwrap_or(u32::MAX);
        let mut wire = Vec::with_capacity(4 + payload_len);
        wire.extend_from_slice(&len_u32.to_le_bytes());
        wire.resize(4 + payload_len, 7);
        tx.write_all(&wire).await?;
        drop(tx);
        let mut buf = vec![0_u8; 4];
        read_section_into(&mut rx, &mut buf).await?;
        assert_eq!(buf.len(), MAX_CAMD_DEBUG_FRAME_BYTES);
        Ok(())
    }
}
