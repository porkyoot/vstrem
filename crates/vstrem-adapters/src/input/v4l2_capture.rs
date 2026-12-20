//! Shared Linux `V4L2` (`v4l`) capture stream and pixel-format decoders (`YUYV`/`YU12`/`MJPG`/`RGB3`).

use std::path::Path;

use v4l::buffer::Type;
use v4l::io::mmap::Stream;
use v4l::io::traits::CaptureStream;
use v4l::video::Capture;
use v4l::{Device, FourCC};
use zune_jpeg::JpegDecoder;

use super::v4l2_lock::V4l2DeviceLock;
use crate::error::AdapterError;

/// Decoded `RGB8` camera frame from a native `V4L2` stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V4l2RawFrame {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Tightly packed `RGB8` bytes (`width * height * 3`).
    pub rgb: Vec<u8>,
}

/// Native Linux `V4L2` mmap camera stream supporting `YUYV`, `YU12`, `MJPG`, and `RGB3`.
pub struct V4l2CameraStream {
    _lock: V4l2DeviceLock,
    stream: Stream<'static>,
    width: u32,
    height: u32,
    fourcc: [u8; 4],
}

impl V4l2CameraStream {
    /// Opens a Linux `V4L2` device path with an exclusive `V4L2` `mmap` lock and negotiates capture.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::CameraBusy`] if the device is already locked, or [`AdapterError::Camera`]
    /// if the device cannot be opened or mmap streaming fails.
    pub fn open(device_path: &Path, width: u32, height: u32) -> Result<Self, AdapterError> {
        let lock = V4l2DeviceLock::acquire(device_path)?;
        let dev = Device::with_path(device_path)
            .map_err(|e| AdapterError::Camera(format!("open {}: {e}", device_path.display())))?;
        let mut fmt = dev
            .format()
            .map_err(|e| AdapterError::Camera(format!("query format: {e}")))?;
        fmt.width = width;
        fmt.height = height;
        let applied = negotiate_v4l2_format(&dev, &mut fmt)?;
        let stream = Stream::with_buffers(&dev, Type::VideoCapture, 4)
            .map_err(|e| AdapterError::Camera(format!("mmap stream: {e}")))?;
        Ok(Self {
            _lock: lock,
            stream,
            width: applied.width,
            height: applied.height,
            fourcc: applied.fourcc.repr,
        })
    }

    /// Dequeues and decodes the next `RGB8` frame from the `V4L2` mmap ring.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::Camera`] on dequeue failure or unsupported/corrupt pixel data.
    pub fn next_rgb_frame(&mut self) -> Result<V4l2RawFrame, AdapterError> {
        let (buf, _meta) = self
            .stream
            .next()
            .map_err(|e| AdapterError::Camera(format!("v4l2 dequeue: {e}")))?;
        let rgb = decode_v4l2_pixels(buf, self.width, self.height, self.fourcc)?;
        Ok(V4l2RawFrame {
            width: self.width,
            height: self.height,
            rgb,
        })
    }
}

fn negotiate_v4l2_format(dev: &Device, fmt: &mut v4l::Format) -> Result<v4l::Format, AdapterError> {
    for candidate in [b"YUYV", b"MJPG", b"YU12", b"RGB3"] {
        fmt.fourcc = FourCC::new(candidate);
        if let Ok(applied) = dev.set_format(fmt)
            && matches!(&applied.fourcc.repr, b"YUYV" | b"MJPG" | b"YU12" | b"RGB3")
        {
            return Ok(applied);
        }
    }
    dev.format()
        .map_err(|e| AdapterError::Camera(format!("fallback format query: {e}")))
}

/// Decodes a raw `V4L2` frame buffer (`YUYV`, `YU12`, `MJPG`, or `RGB3`) into tightly packed `RGB8`.
///
/// # Errors
///
/// Returns [`AdapterError::Camera`] if the `FourCC` is unsupported or `MJPG` decoding fails.
pub fn decode_v4l2_pixels(
    raw: &[u8],
    width: u32,
    height: u32,
    fourcc: [u8; 4],
) -> Result<Vec<u8>, AdapterError> {
    match &fourcc {
        b"YUYV" => Ok(decode_yuyv_to_rgb(raw, width, height)),
        b"YU12" => Ok(decode_yu12_to_rgb(raw, width, height)),
        b"MJPG" => {
            let mut decoder = JpegDecoder::new(std::io::Cursor::new(raw));
            decoder
                .decode()
                .map_err(|e| AdapterError::Camera(format!("mjpeg decode: {e}")))
        }
        b"RGB3" => Ok(raw.to_vec()),
        other => Err(AdapterError::Camera(format!(
            "unsupported V4L2 FourCC: {other:?}"
        ))),
    }
}

/// Target dimensions for scaling a captured `RGB8` frame into `RGBA8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameScaleTarget {
    /// Destination width in pixels.
    pub width: u32,
    /// Destination height in pixels.
    pub height: u32,
}

/// Nearest-neighbor scales an `RGB8` buffer (`src`) into `RGBA8` (`dst`).
#[must_use]
pub fn rgb8_to_scaled_rgba8(raw: &V4l2RawFrame, dst: FrameScaleTarget) -> Vec<u8> {
    let sw = usize::try_from(raw.width).unwrap_or(0);
    let sh = usize::try_from(raw.height).unwrap_or(0);
    let dw = usize::try_from(dst.width).unwrap_or(0);
    let dh = usize::try_from(dst.height).unwrap_or(0);
    if sw == 0
        || sh == 0
        || dw == 0
        || dh == 0
        || raw.rgb.len() < sw.saturating_mul(sh).saturating_mul(3)
    {
        return vec![0_u8; dw.saturating_mul(dh).saturating_mul(4)];
    }
    let mut out = Vec::with_capacity(dw.saturating_mul(dh).saturating_mul(4));
    for dy in 0..dh {
        let sy = (dy * sh) / dh;
        for dx in 0..dw {
            let sx = (dx * sw) / dw;
            let idx = (sy * sw + sx) * 3;
            out.push(raw.rgb[idx]);
            out.push(raw.rgb[idx + 1]);
            out.push(raw.rgb[idx + 2]);
            out.push(255);
        }
    }
    out
}

fn decode_yu12_to_rgb(yu12: &[u8], width: u32, height: u32) -> Vec<u8> {
    let w = usize::try_from(width).unwrap_or(0);
    let h = usize::try_from(height).unwrap_or(0);
    let y_plane = w.saturating_mul(h);
    let uv_w = w / 2;
    let uv_plane = uv_w.saturating_mul(h / 2);
    if y_plane == 0 || yu12.len() < y_plane.saturating_add(uv_plane.saturating_mul(2)) {
        return Vec::new();
    }
    let u_off = y_plane;
    let v_off = y_plane + uv_plane;
    let mut rgb = Vec::with_capacity(y_plane.saturating_mul(3));
    for row in 0..h {
        let uv_row = (row / 2) * uv_w;
        for col in 0..w {
            let luma = i32::from(yu12[row * w + col]);
            let uv_idx = uv_row + (col / 2);
            let cb = i32::from(yu12[u_off + uv_idx]) - 128;
            let cr = i32::from(yu12[v_off + uv_idx]) - 128;
            push_yuv_pixel(&mut rgb, luma, cb, cr);
        }
    }
    rgb
}

fn decode_yuyv_to_rgb(yuyv: &[u8], width: u32, height: u32) -> Vec<u8> {
    let pixel_count = usize::try_from(width)
        .unwrap_or(0)
        .saturating_mul(usize::try_from(height).unwrap_or(0));
    let mut rgb = Vec::with_capacity(pixel_count.saturating_mul(3));
    for chunk in yuyv.as_chunks::<4>().0.iter().take(pixel_count / 2) {
        let u = i32::from(chunk[1]) - 128;
        let v = i32::from(chunk[3]) - 128;
        push_yuv_pixel(&mut rgb, i32::from(chunk[0]), u, v);
        push_yuv_pixel(&mut rgb, i32::from(chunk[2]), u, v);
    }
    rgb
}

fn push_yuv_pixel(out: &mut Vec<u8>, luma: i32, cb: i32, cr: i32) {
    let red = (luma + ((359 * cr) >> 8)).clamp(0, 255);
    let green = (luma - ((88 * cb + 183 * cr) >> 8)).clamp(0, 255);
    let blue = (luma + ((454 * cb) >> 8)).clamp(0, 255);
    out.push(u8::try_from(red).unwrap_or(0));
    out.push(u8::try_from(green).unwrap_or(0));
    out.push(u8::try_from(blue).unwrap_or(0));
}

#[cfg(test)]
mod tests {
    use super::{
        FrameScaleTarget, V4l2RawFrame, decode_v4l2_pixels, decode_yuyv_to_rgb,
        rgb8_to_scaled_rgba8,
    };
    use crate::error::AdapterError;

    #[test]
    fn decodes_yuyv_yu12_and_scales_rgb8_to_rgba8() -> Result<(), AdapterError> {
        let yuyv = [128_u8, 128, 128, 128];
        let rgb = decode_yuyv_to_rgb(&yuyv, 2, 1);
        assert_eq!(rgb, vec![128, 128, 128, 128, 128, 128]);
        assert_eq!(decode_v4l2_pixels(&yuyv, 2, 1, *b"YUYV")?, rgb);
        let yu12 = [128_u8, 128, 128, 128, 128, 128];
        assert_eq!(decode_v4l2_pixels(&yu12, 2, 2, *b"YU12")?.len(), 12);
        assert!(decode_v4l2_pixels(&yuyv, 2, 1, *b"XXXX").is_err());

        let raw = V4l2RawFrame {
            width: 2,
            height: 1,
            rgb: vec![10, 20, 30, 40, 50, 60],
        };
        let rgba = rgb8_to_scaled_rgba8(
            &raw,
            FrameScaleTarget {
                width: 4,
                height: 2,
            },
        );
        assert_eq!(rgba.len(), 4 * 2 * 4);
        assert_eq!(&rgba[0..4], &[10, 20, 30, 255]);
        Ok(())
    }
}
