//! Frame acquisition port (`FrameSource`) with Linux V4L2 (`v4l`) and deterministic synthetic sources.

use std::path::Path;

use v4l::buffer::Type;
use v4l::io::mmap::Stream;
use v4l::io::traits::CaptureStream;
use v4l::video::Capture;
use v4l::{Device, FourCC};
use zune_jpeg::JpegDecoder;

use crate::error::CamdError;

/// Captured `RGB8` camera frame with explicit monotonic timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbFrame {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Tightly packed `RGB8` bytes (`width * height * 3`).
    pub rgb: Vec<u8>,
    /// Monotonic capture timestamp in milliseconds.
    pub timestamp_ms: u64,
}

/// Port for webcam or synthetic frame acquisition.
pub trait FrameSource: Send {
    /// Acquires the next `RGB8` frame tagged with `now_ms`.
    ///
    /// # Errors
    ///
    /// Returns [`CamdError::Capture`] or [`CamdError::Decode`] on device or pixel-format failure.
    fn next_frame(&mut self, now_ms: u64) -> Result<RgbFrame, CamdError>;
}

/// Deterministic headless [`FrameSource`] emitting valid synthetic `RGB8` frames without hardware.
#[derive(Debug, Clone, Copy)]
pub struct SyntheticFrameSource {
    width: u32,
    height: u32,
}

impl SyntheticFrameSource {
    /// Creates a synthetic frame source of size `(width, height)`.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width: width.clamp(16, 1280),
            height: height.clamp(16, 720),
        }
    }
}

impl FrameSource for SyntheticFrameSource {
    fn next_frame(&mut self, now_ms: u64) -> Result<RgbFrame, CamdError> {
        let len = usize::try_from(self.width)
            .unwrap_or(0)
            .saturating_mul(usize::try_from(self.height).unwrap_or(0))
            .saturating_mul(3);
        let luma = u8::try_from((now_ms / 16) % 256).unwrap_or(0);
        Ok(RgbFrame {
            width: self.width,
            height: self.height,
            rgb: vec![luma; len],
            timestamp_ms: now_ms,
        })
    }
}

/// Linux `V4L2` camera frame source supporting `YUYV`, `MJPG`, and `RGB3` capture formats.
pub struct V4l2FrameSource {
    stream: Stream<'static>,
    width: u32,
    height: u32,
    fourcc: [u8; 4],
}

impl V4l2FrameSource {
    /// Opens a Linux `V4L2` device path and negotiates `YUYV` / `MJPG` / `RGB3` capture.
    ///
    /// # Errors
    ///
    /// Returns [`CamdError::Capture`] if the device cannot be opened or mmap streaming fails.
    pub fn open(device_path: &Path, width: u32, height: u32) -> Result<Self, CamdError> {
        let dev = Device::with_path(device_path)
            .map_err(|e| CamdError::Capture(format!("open {}: {e}", device_path.display())))?;
        let mut fmt = dev
            .format()
            .map_err(|e| CamdError::Capture(format!("query format: {e}")))?;
        fmt.width = width;
        fmt.height = height;
        let applied = negotiate_v4l2_format(&dev, &mut fmt)?;
        let stream = Stream::with_buffers(&dev, Type::VideoCapture, 4)
            .map_err(|e| CamdError::Capture(format!("mmap stream: {e}")))?;
        Ok(Self {
            stream,
            width: applied.width,
            height: applied.height,
            fourcc: applied.fourcc.repr,
        })
    }
}

fn negotiate_v4l2_format(dev: &Device, fmt: &mut v4l::Format) -> Result<v4l::Format, CamdError> {
    for candidate in [b"YUYV", b"MJPG", b"YU12", b"RGB3"] {
        fmt.fourcc = FourCC::new(candidate);
        if let Ok(applied) = dev.set_format(fmt)
            && matches!(&applied.fourcc.repr, b"YUYV" | b"MJPG" | b"YU12" | b"RGB3")
        {
            return Ok(applied);
        }
    }
    dev.format()
        .map_err(|e| CamdError::Capture(format!("fallback format query: {e}")))
}

impl FrameSource for V4l2FrameSource {
    fn next_frame(&mut self, now_ms: u64) -> Result<RgbFrame, CamdError> {
        let (buf, _meta) = self
            .stream
            .next()
            .map_err(|e| CamdError::Capture(format!("v4l2 dequeue: {e}")))?;
        let rgb = decode_v4l2_pixels(buf, self.width, self.height, self.fourcc)?;
        Ok(RgbFrame {
            width: self.width,
            height: self.height,
            rgb,
            timestamp_ms: now_ms,
        })
    }
}

fn decode_v4l2_pixels(
    raw: &[u8],
    width: u32,
    height: u32,
    fourcc: [u8; 4],
) -> Result<Vec<u8>, CamdError> {
    match &fourcc {
        b"YUYV" => Ok(decode_yuyv_to_rgb(raw, width, height)),
        b"YU12" => Ok(decode_yu12_to_rgb(raw, width, height)),
        b"MJPG" => {
            let mut decoder = JpegDecoder::new(std::io::Cursor::new(raw));
            decoder
                .decode()
                .map_err(|e| CamdError::Decode(format!("mjpeg decode: {e:?}")))
        }
        b"RGB3" => Ok(raw.to_vec()),
        other => Err(CamdError::Decode(format!(
            "unsupported V4L2 FourCC: {other:?}"
        ))),
    }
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
    use super::{FrameSource, SyntheticFrameSource, decode_v4l2_pixels, decode_yuyv_to_rgb};

    #[test]
    fn synthetic_source_and_yuyv_converter_produce_valid_rgb8()
    -> Result<(), crate::error::CamdError> {
        let mut src = SyntheticFrameSource::new(32, 24);
        let frame = src.next_frame(160)?;
        assert_eq!(frame.width, 32);
        assert_eq!(frame.height, 24);
        assert_eq!(frame.rgb.len(), 32 * 24 * 3);
        assert_eq!(frame.timestamp_ms, 160);

        // Neutral gray YUYV (Y=128, U=128, V=128) -> RGB(128, 128, 128).
        let yuyv = [128_u8, 128, 128, 128];
        let rgb = decode_yuyv_to_rgb(&yuyv, 2, 1);
        assert_eq!(rgb, vec![128, 128, 128, 128, 128, 128]);
        assert_eq!(decode_v4l2_pixels(&yuyv, 2, 1, *b"YUYV")?, rgb);
        let yu12 = [128_u8, 128, 128, 128, 128, 128];
        assert_eq!(decode_v4l2_pixels(&yu12, 2, 2, *b"YU12")?.len(), 12);
        assert!(decode_v4l2_pixels(&yuyv, 2, 1, *b"XXXX").is_err());
        Ok(())
    }
}
