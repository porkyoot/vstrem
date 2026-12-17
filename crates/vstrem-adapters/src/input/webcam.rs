//! Linux `V4L2` face-tracking camera discovery (`/sys/class/video4linux`) and live RGBA capture.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Discovered `V4L2` video capture camera suitable for face tracking and live preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraDeviceInfo {
    /// Device node path (e.g. `"/dev/video10"`).
    pub device_path: String,
    /// Human-readable device label from sysfs (e.g. `"Phone Camera"`).
    pub label: String,
}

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

/// Live background `V4L2` camera capture stream feeding latest `RGBA8` frames without blocking render.
pub struct WebcamCapture {
    device_path: String,
    width: u32,
    height: u32,
    stop_flag: Arc<AtomicBool>,
    latest: Arc<Mutex<Option<WebcamFrame>>>,
    child: Arc<Mutex<Option<Child>>>,
    worker: Option<JoinHandle<()>>,
}

/// Enumerates all available Linux `V4L2` capture cameras from `/sys/class/video4linux`,
/// sorted numerically by `/dev/videoN` index.
#[must_use]
pub fn list_capture_cameras() -> Vec<CameraDeviceInfo> {
    list_capture_cameras_from(Path::new("/sys/class/video4linux"), Path::new("/dev"))
}

fn list_capture_cameras_from(sysfs_dir: &Path, dev_dir: &Path) -> Vec<CameraDeviceInfo> {
    let Ok(entries) = std::fs::read_dir(sysfs_dir) else {
        return Vec::new();
    };
    let mut found: Vec<(u32, CameraDeviceInfo)> = entries
        .flatten()
        .filter_map(|entry| parse_sysfs_video_entry(&entry.path(), dev_dir))
        .collect();
    found.sort_by_key(|(idx, _)| *idx);
    found.into_iter().map(|(_, info)| info).collect()
}

fn parse_sysfs_video_entry(entry_path: &Path, dev_dir: &Path) -> Option<(u32, CameraDeviceInfo)> {
    let fname = entry_path.file_name()?.to_str()?;
    let idx: u32 = fname.strip_prefix("video")?.parse().ok()?;
    let dev_path = dev_dir.join(fname);
    if !dev_path.exists() {
        return None;
    }
    let raw_name = std::fs::read_to_string(entry_path.join("name")).unwrap_or_default();
    let trimmed = raw_name.trim();
    let label = if trimmed.is_empty() {
        fname.to_owned()
    } else {
        trimmed.to_owned()
    };
    Some((
        idx,
        CameraDeviceInfo {
            device_path: dev_path.display().to_string(),
            label,
        },
    ))
}

impl WebcamCapture {
    /// Starts capturing scaled `RGBA8` frames from `device_path` (e.g. `"/dev/video10"`)
    /// on a background thread using `ffmpeg` `v4l2` input.
    ///
    /// # Errors
    ///
    /// Returns an error string if `ffmpeg` cannot be spawned or its stdout pipe is unavailable.
    pub fn start(device_path: &str, width: u32, height: u32) -> Result<Self, String> {
        let size = CaptureSize {
            width: width.clamp(64, 1280),
            height: height.clamp(64, 720),
        };
        let mut proc = spawn_ffmpeg_v4l2(device_path, size)?;
        let Some(stdout) = proc.stdout.take() else {
            terminate_child(&mut proc);
            return Err("ffmpeg stdout pipe unavailable".to_owned());
        };
        let stop_flag = Arc::new(AtomicBool::new(false));
        let latest = Arc::new(Mutex::new(None));
        let child = Arc::new(Mutex::new(Some(proc)));

        let t_stop = Arc::clone(&stop_flag);
        let t_latest = Arc::clone(&latest);
        let worker = std::thread::spawn(move || {
            read_rgba_loop(stdout, size, &t_stop, &t_latest);
        });
        Ok(Self {
            device_path: device_path.to_owned(),
            width: size.width,
            height: size.height,
            stop_flag,
            latest,
            child,
            worker: Some(worker),
        })
    }

    /// Returns the active `V4L2` device path.
    #[must_use]
    pub fn device_path(&self) -> &str {
        &self.device_path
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

impl Drop for WebcamCapture {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Ok(mut guard) = self.child.lock()
            && let Some(mut proc) = guard.take()
        {
            terminate_child(&mut proc);
        }
        if let Some(handle) = self.worker.take()
            && handle.join().is_err()
        {
            tracing::debug!("webcam_reader_thread_panicked");
        }
    }
}

fn spawn_ffmpeg_v4l2(device_path: &str, size: CaptureSize) -> Result<Child, String> {
    let filter = format!("scale={}:{},format=rgba", size.width, size.height);
    Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "v4l2",
            "-i",
            device_path,
            "-vf",
            &filter,
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn ffmpeg v4l2 capture for {device_path}: {e}"))
}

fn terminate_child(proc: &mut Child) {
    if let Err(err) = proc.kill() {
        tracing::trace!(error = %err, "webcam_ffmpeg_already_exited");
    }
    if let Err(err) = proc.wait() {
        tracing::trace!(error = %err, "webcam_ffmpeg_wait_failed");
    }
}

#[derive(Clone, Copy)]
struct CaptureSize {
    width: u32,
    height: u32,
}

fn read_rgba_loop(
    mut reader: impl Read,
    size: CaptureSize,
    stop: &AtomicBool,
    latest: &Mutex<Option<WebcamFrame>>,
) {
    let frame_bytes = usize::try_from(size.width)
        .unwrap_or(0)
        .saturating_mul(usize::try_from(size.height).unwrap_or(0))
        .saturating_mul(4);
    if frame_bytes == 0 {
        return;
    }
    let mut buf = vec![0_u8; frame_bytes];
    while !stop.load(Ordering::Relaxed) {
        if reader.read_exact(&mut buf).is_err() {
            break;
        }
        if let Ok(mut slot) = latest.lock() {
            *slot = Some(WebcamFrame {
                width: size.width,
                height: size.height,
                rgba: buf.clone(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{CameraDeviceInfo, list_capture_cameras_from};

    #[test]
    fn returns_empty_when_sysfs_dir_does_not_exist() {
        let missing = Path::new("/nonexistent_vstrem_sysfs_dir");
        assert_eq!(
            list_capture_cameras_from(missing, missing),
            Vec::<CameraDeviceInfo>::new()
        );
        let info = CameraDeviceInfo {
            device_path: "/dev/video10".to_owned(),
            label: "Phone Camera".to_owned(),
        };
        assert_eq!(info.device_path, "/dev/video10");
        assert_eq!(info.label, "Phone Camera");
    }
}
