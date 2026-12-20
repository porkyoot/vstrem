//! Single-owner `V4L2` `mmap` device lock and deterministic preview socket path resolution.

use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::error::AdapterError;

fn active_v4l2_set() -> &'static Mutex<BTreeSet<PathBuf>> {
    static SET: OnceLock<Mutex<BTreeSet<PathBuf>>> = OnceLock::new();
    SET.get_or_init(|| Mutex::new(BTreeSet::new()))
}

fn canonical_or_raw(device_path: &Path) -> PathBuf {
    if let Ok(path) = std::fs::canonicalize(device_path) {
        return path;
    }
    device_path.to_path_buf()
}

fn sanitize_device_slug(device_path: &Path) -> String {
    canonical_or_raw(device_path)
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// Resolves the runtime directory (`$XDG_RUNTIME_DIR` or `/tmp`) for local `0o600` camera coordination.
#[must_use]
pub fn camera_runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map_or_else(std::env::temp_dir, PathBuf::from)
}

/// Returns the default `0o600` Unix domain socket path for `vstrem-camd` preview frame delegation.
#[must_use]
pub fn default_cam_relay_socket(device_path: &Path) -> PathBuf {
    let slug = sanitize_device_slug(device_path);
    camera_runtime_dir().join(format!("vstrem-camd-preview{slug}.sock"))
}

fn pid_is_alive(lock_file: &Path) -> bool {
    let Ok(raw) = std::fs::read_to_string(lock_file) else {
        return false;
    };
    let Ok(pid) = raw.trim().parse::<u32>() else {
        return false;
    };
    Path::new(&format!("/proc/{pid}")).exists()
}

/// RAII exclusive guard preventing concurrent `V4L2` `VIDIOC_REQBUFS` `mmap` opens on `/dev/videoN`.
#[derive(Debug)]
pub struct V4l2DeviceLock {
    canonical_device: PathBuf,
    lock_file: PathBuf,
}

impl V4l2DeviceLock {
    /// Acquires an exclusive `V4L2` `mmap` lock for `device_path` inside [`camera_runtime_dir`].
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::CameraBusy`] if another live owner already holds the device.
    pub fn acquire(device_path: &Path) -> Result<Self, AdapterError> {
        Self::acquire_in(device_path, &camera_runtime_dir())
    }

    /// Acquires an exclusive `V4L2` `mmap` lock for `device_path` inside `lock_dir`.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::CameraBusy`] if the device is already locked by this or another live process.
    pub fn acquire_in(device_path: &Path, lock_dir: &Path) -> Result<Self, AdapterError> {
        let canonical = canonical_or_raw(device_path);
        let dev_label = canonical.display().to_string();
        {
            let mut guard = active_v4l2_set()
                .lock()
                .map_err(|_| AdapterError::Camera("v4l2 lock registry poisoned".to_owned()))?;
            if !guard.insert(canonical.clone()) {
                return Err(AdapterError::CameraBusy(dev_label));
            }
        }
        let slug = sanitize_device_slug(&canonical);
        let lock_file = lock_dir.join(format!("vstrem-v4l2{slug}.lock"));
        if let Err(err) = write_exclusive_pid_lock(&lock_file, &dev_label) {
            if let Ok(mut guard) = active_v4l2_set().lock() {
                guard.remove(&canonical);
            }
            return Err(err);
        }
        Ok(Self {
            canonical_device: canonical,
            lock_file,
        })
    }
}

fn write_exclusive_pid_lock(lock_file: &Path, dev_label: &str) -> Result<(), AdapterError> {
    if lock_file.exists() {
        if pid_is_alive(lock_file) {
            return Err(AdapterError::CameraBusy(dev_label.to_owned()));
        }
        if let Err(err) = std::fs::remove_file(lock_file) {
            tracing::debug!(error = %err, "stale_v4l2_lock_cleanup_skipped");
        }
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(lock_file)
        .map_err(|_| AdapterError::CameraBusy(dev_label.to_owned()))?;
    write!(file, "{}", std::process::id())
        .map_err(|e| AdapterError::Camera(format!("write v4l2 pid lock: {e}")))
}

impl Drop for V4l2DeviceLock {
    fn drop(&mut self) {
        if let Ok(mut guard) = active_v4l2_set().lock() {
            guard.remove(&self.canonical_device);
        }
        if let Err(err) = std::fs::remove_file(&self.lock_file) {
            tracing::trace!(error = %err, "v4l2_lock_file_already_removed");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{V4l2DeviceLock, default_cam_relay_socket};
    use crate::error::AdapterError;

    #[test]
    fn acquires_and_releases_exclusive_device_slot() -> Result<(), AdapterError> {
        let sock = default_cam_relay_socket(Path::new("/dev/video9"));
        assert!(sock.to_string_lossy().contains("video9"));

        let dir = std::env::temp_dir().join(format!("vstrem_lock_unit_{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| AdapterError::Camera(e.to_string()))?;
        let dev = dir.join("video9");
        let guard = V4l2DeviceLock::acquire_in(&dev, &dir)?;
        assert!(matches!(
            V4l2DeviceLock::acquire_in(&dev, &dir),
            Err(AdapterError::CameraBusy(_))
        ));
        drop(guard);
        let second = V4l2DeviceLock::acquire_in(&dev, &dir)?;
        drop(second);
        std::fs::remove_dir_all(&dir).map_err(|e| AdapterError::Camera(e.to_string()))?;
        Ok(())
    }
}
