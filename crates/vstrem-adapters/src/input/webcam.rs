//! Conflict-free camera preview capture delegating to `vstrem-camd` before direct `V4L2` `mmap`.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use super::cam_relay::{fetch_relay_frame, probe_relay_socket};
use super::v4l2_capture::{FrameScaleTarget, V4l2CameraStream, rgb8_to_scaled_rgba8};
use super::v4l2_lock::default_cam_relay_socket;
pub use super::webcam_discovery::{CameraDeviceInfo, list_capture_cameras};

/// Decoded `RGBA8` frame captured from a face-tracking camera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebcamFrame {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Tightly packed `RGBA8` pixel bytes (`width * height * 4`).
    pub rgba: Vec<u8>,
}

/// Active transport mode of [`WebcamCapture`] avoiding double `V4L2` `mmap` locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebcamCaptureMode {
    /// Delegated zero-conflict subscription to `vstrem-camd`'s `0o600` preview frame relay.
    DelegatedRelay,
    /// Direct exclusive `V4L2` `mmap` capture when `vstrem-camd` is not running.
    DirectV4l2,
}

/// Live background camera capture stream feeding latest `RGBA8` frames without blocking render.
pub struct WebcamCapture {
    device_path: String,
    mode: WebcamCaptureMode,
    width: u32,
    height: u32,
    stop_flag: Arc<AtomicBool>,
    latest: Arc<Mutex<Option<WebcamFrame>>>,
    worker: Option<JoinHandle<()>>,
}

impl WebcamCapture {
    /// Starts capturing scaled `RGBA8` frames from `device_path`, automatically delegating to
    /// `vstrem-camd`'s `0o600` preview relay socket when active to avoid double `V4L2` `mmap` locks.
    ///
    /// # Errors
    ///
    /// Returns an error string if neither a `vstrem-camd` relay nor an unlocked `V4L2` device is available.
    pub fn start(device_path: &str, width: u32, height: u32) -> Result<Self, String> {
        Self::start_with_relay(device_path, width, height, None)
    }

    /// Starts capturing scaled `RGBA8` frames, checking `explicit_relay` (or the default per-device
    /// `vstrem-camd` relay socket) before falling back to direct exclusive `V4L2` `mmap` capture.
    ///
    /// # Errors
    ///
    /// Returns an error string if relay connection and direct `V4L2` capture both fail.
    pub fn start_with_relay(
        device_path: &str,
        width: u32,
        height: u32,
        explicit_relay: Option<&Path>,
    ) -> Result<Self, String> {
        let target = FrameScaleTarget {
            width: width.clamp(64, 1280),
            height: height.clamp(64, 720),
        };
        let relay_path = explicit_relay.map_or_else(
            || default_cam_relay_socket(Path::new(device_path)),
            Path::to_path_buf,
        );
        if probe_relay_socket(&relay_path) {
            return Ok(spawn_capture_worker(
                device_path,
                WebcamCaptureMode::DelegatedRelay,
                target,
                move |stop, latest| relay_rgba_loop(&relay_path, target, stop, latest),
            ));
        }
        let stream = V4l2CameraStream::open(Path::new(device_path), target.width, target.height)
            .map_err(|e| format!("open v4l2 capture for {device_path}: {e}"))?;
        Ok(spawn_capture_worker(
            device_path,
            WebcamCaptureMode::DirectV4l2,
            target,
            move |stop, latest| capture_rgba_loop(stream, target, stop, latest),
        ))
    }

    /// Returns the active `V4L2` device path.
    #[must_use]
    pub fn device_path(&self) -> &str {
        &self.device_path
    }

    /// Returns whether capture is delegated via `vstrem-camd` or direct exclusive `V4L2`.
    #[must_use]
    pub const fn mode(&self) -> WebcamCaptureMode {
        self.mode
    }

    /// Returns the capture frame dimensions `(width, height)`.
    #[must_use]
    pub const fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Takes the most recently captured `RGBA8` frame if a new one arrived since the last call.
    #[must_use]
    pub fn take_latest_frame(&self) -> Option<WebcamFrame> {
        self.latest.try_lock().ok().and_then(|mut slot| slot.take())
    }
}

fn spawn_capture_worker(
    device_path: &str,
    mode: WebcamCaptureMode,
    target: FrameScaleTarget,
    run_loop: impl FnOnce(&AtomicBool, &Mutex<Option<WebcamFrame>>) + Send + 'static,
) -> WebcamCapture {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let latest = Arc::new(Mutex::new(None));
    let t_stop = Arc::clone(&stop_flag);
    let t_latest = Arc::clone(&latest);
    let worker = std::thread::spawn(move || run_loop(&t_stop, &t_latest));
    WebcamCapture {
        device_path: device_path.to_owned(),
        mode,
        width: target.width,
        height: target.height,
        stop_flag,
        latest,
        worker: Some(worker),
    }
}

impl Drop for WebcamCapture {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.worker.take()
            && handle.join().is_err()
        {
            tracing::debug!("webcam_reader_thread_panicked");
        }
    }
}

fn store_scaled_frame(
    raw: &super::v4l2_capture::V4l2RawFrame,
    target: FrameScaleTarget,
    latest: &Mutex<Option<WebcamFrame>>,
) {
    let rgba = rgb8_to_scaled_rgba8(raw, target);
    if let Ok(mut slot) = latest.lock() {
        *slot = Some(WebcamFrame {
            width: target.width,
            height: target.height,
            rgba,
        });
    }
}

fn relay_rgba_loop(
    relay_path: &Path,
    target: FrameScaleTarget,
    stop: &AtomicBool,
    latest: &Mutex<Option<WebcamFrame>>,
) {
    while !stop.load(Ordering::Relaxed) {
        match fetch_relay_frame(relay_path) {
            Ok(Some(raw)) => store_scaled_frame(&raw, target, latest),
            Ok(None) => {}
            Err(_) => break,
        }
        std::thread::sleep(Duration::from_millis(33));
    }
}

fn capture_rgba_loop(
    mut stream: V4l2CameraStream,
    target: FrameScaleTarget,
    stop: &AtomicBool,
    latest: &Mutex<Option<WebcamFrame>>,
) {
    while !stop.load(Ordering::Relaxed) {
        let Ok(raw) = stream.next_rgb_frame() else {
            break;
        };
        store_scaled_frame(&raw, target, latest);
    }
}

#[cfg(test)]
mod tests {
    use super::{WebcamCapture, WebcamCaptureMode};
    use crate::input::cam_relay::CamdFrameRelay;

    #[test]
    fn webcam_capture_delegates_to_relay_and_clamps_dimensions() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("vstrem_wcam_unit_{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let sock = dir.join("relay.sock");
        let relay = CamdFrameRelay::bind(&sock).map_err(|e| e.to_string())?;
        let cap = WebcamCapture::start_with_relay("/dev/video0", 16, 16, Some(&sock))?;
        assert_eq!(cap.mode(), WebcamCaptureMode::DelegatedRelay);
        assert_eq!(cap.dimensions(), (64, 64));
        assert_eq!(cap.device_path(), "/dev/video0");
        drop(cap);
        drop(relay);
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(())
    }
}
