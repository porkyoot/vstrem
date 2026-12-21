//! Binary wire contract for passive `vstrem-camd` live face-tracking debug frames.

use serde::{Deserialize, Serialize};
use vstrem_tokens::f32_to_u32_round_clamped;

use crate::error::IpcError;

/// Little-endian 4-byte magic (`"VCD1"`) identifying a `vstrem-camd` debug frame.
pub const CAMD_DEBUG_MAGIC: u32 = 0x3144_4356;

/// Strict upper bound (`512 KiB`) on any encoded `vstrem-camd` debug wire frame.
pub const MAX_CAMD_DEBUG_FRAME_BYTES: usize = 524_288;

const SECTION_HEADER_BYTES: usize = 16;

const fn default_mirror_x() -> bool {
    true
}

/// Compact JSON telemetry header transmitted alongside landmarks and downsampled RGB8 video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CamdDebugMeta {
    /// Monotonic frame sequence number.
    pub seq: u64,
    /// Full capture width in pixels.
    pub frame_w: u32,
    /// Full capture height in pixels.
    pub frame_h: u32,
    /// Downsampled RGB8 thumbnail width in pixels.
    pub thumb_w: u32,
    /// Downsampled RGB8 thumbnail height in pixels.
    pub thumb_h: u32,
    /// Face detection confidence in `[0.0, 1.0]`.
    pub confidence: f32,
    /// `true` when the face passed the anatomical sanity gate on this frame.
    pub face_tracked: bool,
    /// Consecutive frames held/rejected since the last valid face detection.
    pub hold_frames: u32,
    /// Camera capture duration in milliseconds.
    pub capture_ms: f32,
    /// ONNX / synthetic inference duration in milliseconds.
    pub infer_ms: f32,
    /// Normalized `[x, y, w, h]` face ROI in `[0.0, 1.0]`.
    pub roi_norm: [f32; 4],
    /// Raw unfiltered head Euler angles `[yaw, pitch, roll]` in degrees.
    pub raw_euler_deg: [f32; 3],
    /// 1€-filtered head Euler angles `[yaw, pitch, roll]` in degrees.
    pub filtered_euler_deg: [f32; 3],
    /// Smoothed `JawOpen` blendshape weight in `[0.0, 1.0]`.
    pub jaw_open: f32,
    /// Smoothed `[EyeBlinkLeft, EyeBlinkRight]` weights in `[0.0, 1.0]`.
    pub blink_lr: [f32; 2],
    /// Whether horizontal webcam mirroring is enabled.
    #[serde(default = "default_mirror_x")]
    pub mirror_x: bool,
}

/// Decoded live camera debug frame (metadata + 2D normalized landmarks + RGB8 thumbnail).
#[derive(Debug, Clone, PartialEq)]
pub struct CamdDebugFrame {
    /// Telemetry and pose metadata.
    pub meta: CamdDebugMeta,
    /// Normalized `[0.0, 1.0]^2` 2D landmarks (`468` or `478` points when tracked).
    pub landmarks_norm: Vec<[f32; 2]>,
    /// Tightly packed `RGB8` thumbnail (`thumb_w * thumb_h * 3` bytes).
    pub rgb_thumb: Vec<u8>,
}

fn expected_rgb_len(thumb_w: u32, thumb_h: u32) -> Result<usize, IpcError> {
    let w = usize::try_from(thumb_w).map_err(|_| IpcError::Codec("thumb_w overflow".to_owned()))?;
    let h = usize::try_from(thumb_h).map_err(|_| IpcError::Codec("thumb_h overflow".to_owned()))?;
    w.checked_mul(h)
        .and_then(|px| px.checked_mul(3))
        .ok_or_else(|| IpcError::Codec("rgb thumbnail size overflow".to_owned()))
}

fn quantize_norm_u16(val: f32) -> u16 {
    let clamped = if val.is_finite() {
        val.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let scaled = f32_to_u32_round_clamped(clamped * 65_535.0, u32::from(u16::MAX));
    u16::try_from(scaled).unwrap_or(u16::MAX)
}

fn dequantize_norm_u16(q: u16) -> f32 {
    f32::from(q) / 65_535.0
}

fn checked_wire_total(meta_len: usize, lm_len: usize, rgb_len: usize) -> Result<usize, IpcError> {
    let total = SECTION_HEADER_BYTES
        .checked_add(meta_len)
        .and_then(|n| n.checked_add(lm_len))
        .and_then(|n| n.checked_add(rgb_len))
        .ok_or_else(|| IpcError::Codec("camd debug frame length overflow".to_owned()))?;
    if total > MAX_CAMD_DEBUG_FRAME_BYTES {
        return Err(IpcError::PayloadTooLarge {
            actual: total,
            limit: MAX_CAMD_DEBUG_FRAME_BYTES,
        });
    }
    Ok(total)
}

/// Encodes a [`CamdDebugFrame`] into the bounded binary wire format:
/// `[u32 magic][u32 meta_len][meta JSON][u32 lm_len][lm u16 LE pairs][u32 rgb_len][rgb bytes]`.
///
/// # Errors
///
/// Returns [`IpcError::Codec`] on serialization or RGB length mismatch, or
/// [`IpcError::PayloadTooLarge`] if the encoded frame exceeds [`MAX_CAMD_DEBUG_FRAME_BYTES`].
pub fn encode_camd_debug_frame(frame: &CamdDebugFrame) -> Result<Vec<u8>, IpcError> {
    let expected_rgb = expected_rgb_len(frame.meta.thumb_w, frame.meta.thumb_h)?;
    if frame.rgb_thumb.len() != expected_rgb {
        return Err(IpcError::Codec(format!(
            "rgb_thumb length {} does not match {}x{}x3 ({expected_rgb})",
            frame.rgb_thumb.len(),
            frame.meta.thumb_w,
            frame.meta.thumb_h,
        )));
    }
    let meta_bytes =
        serde_json::to_vec(&frame.meta).map_err(|err| IpcError::Codec(err.to_string()))?;
    let lm_len = frame
        .landmarks_norm
        .len()
        .checked_mul(4)
        .ok_or_else(|| IpcError::Codec("landmarks length overflow".to_owned()))?;
    let total = checked_wire_total(meta_bytes.len(), lm_len, frame.rgb_thumb.len())?;

    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&CAMD_DEBUG_MAGIC.to_le_bytes());
    let meta_len_u32 =
        u32::try_from(meta_bytes.len()).map_err(|_| IpcError::Codec("meta_len u32".to_owned()))?;
    let lm_len_u32 = u32::try_from(lm_len).map_err(|_| IpcError::Codec("lm_len u32".to_owned()))?;
    let rgb_len_u32 = u32::try_from(frame.rgb_thumb.len())
        .map_err(|_| IpcError::Codec("rgb_len u32".to_owned()))?;
    out.extend_from_slice(&meta_len_u32.to_le_bytes());
    out.extend_from_slice(&meta_bytes);
    out.extend_from_slice(&lm_len_u32.to_le_bytes());
    for &[x, y] in &frame.landmarks_norm {
        out.extend_from_slice(&quantize_norm_u16(x).to_le_bytes());
        out.extend_from_slice(&quantize_norm_u16(y).to_le_bytes());
    }
    out.extend_from_slice(&rgb_len_u32.to_le_bytes());
    out.extend_from_slice(&frame.rgb_thumb);
    Ok(out)
}

fn read_u32_le(bytes: &[u8], cursor: &mut usize) -> Result<u32, IpcError> {
    let end = cursor
        .checked_add(4)
        .ok_or_else(|| IpcError::Codec("cursor overflow".to_owned()))?;
    let slice = bytes
        .get(*cursor..end)
        .ok_or_else(|| IpcError::Codec("truncated camd debug header".to_owned()))?;
    *cursor = end;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_section<'a>(bytes: &'a [u8], cursor: &mut usize) -> Result<&'a [u8], IpcError> {
    let len = usize::try_from(read_u32_le(bytes, cursor)?)
        .map_err(|_| IpcError::Codec("section length overflow".to_owned()))?;
    let end = cursor
        .checked_add(len)
        .ok_or_else(|| IpcError::Codec("section end overflow".to_owned()))?;
    let slice = bytes
        .get(*cursor..end)
        .ok_or_else(|| IpcError::Codec("truncated camd debug section".to_owned()))?;
    *cursor = end;
    Ok(slice)
}

/// Decodes a bounded binary wire frame into a validated [`CamdDebugFrame`].
///
/// # Errors
///
/// Returns [`IpcError::PayloadTooLarge`] if `bytes.len() > MAX_CAMD_DEBUG_FRAME_BYTES`,
/// or [`IpcError::Codec`] on invalid magic, truncated sections, bad JSON, or mismatched lengths.
pub fn decode_camd_debug_frame(bytes: &[u8]) -> Result<CamdDebugFrame, IpcError> {
    if bytes.len() > MAX_CAMD_DEBUG_FRAME_BYTES {
        return Err(IpcError::PayloadTooLarge {
            actual: bytes.len(),
            limit: MAX_CAMD_DEBUG_FRAME_BYTES,
        });
    }
    let mut cursor = 0_usize;
    let magic = read_u32_le(bytes, &mut cursor)?;
    if magic != CAMD_DEBUG_MAGIC {
        return Err(IpcError::Codec(format!("invalid magic 0x{magic:08x}")));
    }
    let meta_slice = read_section(bytes, &mut cursor)?;
    let meta: CamdDebugMeta =
        serde_json::from_slice(meta_slice).map_err(|err| IpcError::Codec(err.to_string()))?;
    let lm_slice = read_section(bytes, &mut cursor)?;
    if lm_slice.len() % 4 != 0 {
        return Err(IpcError::Codec(
            "landmarks byte length not multiple of 4".to_owned(),
        ));
    }
    let mut landmarks_norm = Vec::with_capacity(lm_slice.len() / 4);
    for chunk in lm_slice.as_chunks::<4>().0 {
        let qx = u16::from_le_bytes([chunk[0], chunk[1]]);
        let qy = u16::from_le_bytes([chunk[2], chunk[3]]);
        landmarks_norm.push([dequantize_norm_u16(qx), dequantize_norm_u16(qy)]);
    }
    let rgb_slice = read_section(bytes, &mut cursor)?;
    let expected_rgb = expected_rgb_len(meta.thumb_w, meta.thumb_h)?;
    if rgb_slice.len() != expected_rgb {
        return Err(IpcError::Codec("rgb_thumb length mismatch".to_owned()));
    }
    if cursor != bytes.len() {
        return Err(IpcError::Codec(
            "trailing bytes in camd debug frame".to_owned(),
        ));
    }
    Ok(CamdDebugFrame {
        meta,
        landmarks_norm,
        rgb_thumb: rgb_slice.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_CAMD_DEBUG_FRAME_BYTES, checked_wire_total, decode_camd_debug_frame, default_mirror_x,
        quantize_norm_u16,
    };
    use crate::error::IpcError;

    #[test]
    fn quantizes_bounds_defaults_mirror_and_enforces_exact_limit() {
        assert!(default_mirror_x());
        assert_eq!(quantize_norm_u16(0.0), 0);
        assert_eq!(quantize_norm_u16(1.0), u16::MAX);
        assert_eq!(quantize_norm_u16(f32::NAN), 0);
        assert!(checked_wire_total(100, 0, MAX_CAMD_DEBUG_FRAME_BYTES - 116).is_ok());
        assert!(matches!(
            checked_wire_total(100, 0, MAX_CAMD_DEBUG_FRAME_BYTES - 115),
            Err(IpcError::PayloadTooLarge { .. })
        ));
        assert!(matches!(
            decode_camd_debug_frame(&vec![0_u8; MAX_CAMD_DEBUG_FRAME_BYTES]),
            Err(IpcError::Codec(_))
        ));
    }
}
