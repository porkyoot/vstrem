//! Frame acquisition port (`FrameSource`) with shared Linux V4L2 (`vstrem-adapters`) and synthetic sources.

use std::path::Path;

use vstrem_adapters::V4l2CameraStream;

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

/// Linux `V4L2` camera frame source backed by [`vstrem_adapters::V4l2CameraStream`].
pub struct V4l2FrameSource {
    stream: V4l2CameraStream,
}

impl V4l2FrameSource {
    /// Opens a Linux `V4L2` device path and negotiates `YUYV` / `MJPG` / `YU12` / `RGB3` capture.
    ///
    /// # Errors
    ///
    /// Returns [`CamdError::Capture`] if the device cannot be opened or mmap streaming fails.
    pub fn open(device_path: &Path, width: u32, height: u32) -> Result<Self, CamdError> {
        let stream = V4l2CameraStream::open(device_path, width, height)
            .map_err(|e| CamdError::Capture(e.to_string()))?;
        Ok(Self { stream })
    }
}

impl FrameSource for V4l2FrameSource {
    fn next_frame(&mut self, now_ms: u64) -> Result<RgbFrame, CamdError> {
        let raw = self
            .stream
            .next_rgb_frame()
            .map_err(|e| CamdError::Capture(e.to_string()))?;
        Ok(RgbFrame {
            width: raw.width,
            height: raw.height,
            rgb: raw.rgb,
            timestamp_ms: now_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{FrameSource, SyntheticFrameSource};

    #[test]
    fn synthetic_source_produces_valid_rgb8() -> Result<(), crate::error::CamdError> {
        let mut src = SyntheticFrameSource::new(32, 24);
        let frame = src.next_frame(160)?;
        assert_eq!(frame.width, 32);
        assert_eq!(frame.height, 24);
        assert_eq!(frame.rgb.len(), 32 * 24 * 3);
        assert_eq!(frame.timestamp_ms, 160);
        Ok(())
    }
}
