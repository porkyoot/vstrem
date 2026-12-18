//! Linux `V4L2` face-tracking camera discovery (`/sys/class/video4linux`) and native RGBA capture.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use super::v4l2_capture::{FrameScaleTarget, V4l2CameraStream, rgb8_to_scaled_rgba8};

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
    /// on a background thread using native `V4L2` (`v4l` + `zune-jpeg`).
    ///
    /// # Errors
    ///
    /// Returns an error string if the `V4L2` device cannot be opened or mmap streaming fails.
    pub fn start(device_path: &str, width: u32, height: u32) -> Result<Self, String> {
        let target_w = width.clamp(64, 1280);
        let target_h = height.clamp(64, 720);
        let stream = V4l2CameraStream::open(Path::new(device_path), target_w, target_h)
            .map_err(|e| format!("open v4l2 capture for {device_path}: {e}"))?;
        let stop_flag = Arc::new(AtomicBool::new(false));
        let latest = Arc::new(Mutex::new(None));

        let t_stop = Arc::clone(&stop_flag);
        let t_latest = Arc::clone(&latest);
        let target = FrameScaleTarget {
            width: target_w,
            height: target_h,
        };
        let worker = std::thread::spawn(move || {
            capture_rgba_loop(stream, target, &t_stop, &t_latest);
        });
        Ok(Self {
            device_path: device_path.to_owned(),
            width: target_w,
            height: target_h,
            stop_flag,
            latest,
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
        if let Some(handle) = self.worker.take()
            && handle.join().is_err()
        {
            tracing::debug!("webcam_reader_thread_panicked");
        }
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
        let rgba = rgb8_to_scaled_rgba8(&raw, target);
        if let Ok(mut slot) = latest.lock() {
            *slot = Some(WebcamFrame {
                width: target.width,
                height: target.height,
                rgba,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::list_capture_cameras_from;

    #[test]
    fn lists_and_sorts_sysfs_cameras_numerically() -> Result<(), Box<dyn std::error::Error>> {
        let missing = Path::new("/nonexistent_vstrem_sysfs_dir");
        assert_eq!(list_capture_cameras_from(missing, missing).len(), 0);

        let root = std::env::temp_dir().join(format!("vstrem_webcam_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let sysfs = root.join("sysfs");
        let dev = root.join("dev");
        std::fs::create_dir_all(sysfs.join("video10"))?;
        std::fs::create_dir_all(sysfs.join("video2"))?;
        std::fs::create_dir_all(sysfs.join("video99"))?;
        std::fs::create_dir_all(&dev)?;
        std::fs::write(sysfs.join("video10/name"), "  Phone Camera \n")?;
        std::fs::write(sysfs.join("video2/name"), "")?;
        std::fs::write(dev.join("video10"), b"")?;
        std::fs::write(dev.join("video2"), b"")?;

        let cams = list_capture_cameras_from(&sysfs, &dev);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(cams.len(), 2);
        assert_eq!(cams[0].label, "video2");
        assert_eq!(cams[1].label, "Phone Camera");
        assert!(cams[0].device_path.ends_with("video2"));
        assert!(cams[1].device_path.ends_with("video10"));
        Ok(())
    }
}
