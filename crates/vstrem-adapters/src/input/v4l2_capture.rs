//! Shared Linux `V4L2` (`v4l`) mmap capture stream and re-exported pixel decoders.

use std::path::Path;

use v4l::buffer::Type;
use v4l::io::mmap::Stream;
use v4l::io::traits::CaptureStream;
use v4l::video::Capture;
use v4l::{Device, FourCC};

use super::v4l2_lock::V4l2DeviceLock;
pub use super::v4l2_pixels::{
    FrameScaleTarget, V4l2RawFrame, decode_v4l2_pixels, rgb8_to_scaled_rgba8, slice_v4l2_payload,
};
use crate::error::AdapterError;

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
    /// Returns [`AdapterError::Camera`] on dequeue failure, empty `bytesused`, or corrupt pixel data.
    pub fn next_rgb_frame(&mut self) -> Result<V4l2RawFrame, AdapterError> {
        let (buf, meta) = self
            .stream
            .next()
            .map_err(|e| AdapterError::Camera(format!("v4l2 dequeue: {e}")))?;
        let payload = slice_v4l2_payload(buf, meta.bytesused)?;
        let rgb = decode_v4l2_pixels(payload, self.width, self.height, self.fourcc)?;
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::V4l2CameraStream;
    use crate::error::AdapterError;

    #[test]
    fn open_nonexistent_v4l2_device_returns_camera_error() {
        let res = V4l2CameraStream::open(Path::new("/dev/nonexistent_vstrem_video99"), 640, 480);
        assert!(matches!(res, Err(AdapterError::Camera(_))));
    }
}
