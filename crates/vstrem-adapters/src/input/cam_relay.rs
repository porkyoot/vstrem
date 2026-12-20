//! Non-blocking `0o600` Unix domain socket frame relay from `vstrem-camd` to `WebcamCapture`.

use std::io::{Read as _, Write as _};
use std::os::unix::fs::{FileTypeExt as _, PermissionsExt as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use super::v4l2_capture::V4l2RawFrame;
use crate::error::AdapterError;

const MAX_PREVIEW_W: u32 = 320;
const MAX_PREVIEW_H: u32 = 240;
const MAX_RELAY_BYTES: usize = (MAX_PREVIEW_W as usize) * (MAX_PREVIEW_H as usize) * 3;
const FRAME_REQ_BYTE: u8 = b'F';

fn prepare_socket_path(socket_path: &Path) -> Result<(), AdapterError> {
    if let Ok(meta) = std::fs::symlink_metadata(socket_path) {
        if !meta.file_type().is_socket() {
            return Err(AdapterError::Camera(format!(
                "refusing to overwrite non-socket path {}",
                socket_path.display()
            )));
        }
        std::fs::remove_file(socket_path)
            .map_err(|e| AdapterError::Camera(format!("cleanup stale relay socket: {e}")))?;
    }
    if let Some(parent) = socket_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| AdapterError::Camera(format!("create relay dir: {e}")))?;
    }
    Ok(())
}

fn downscale_rgb_preview(width: u32, height: u32, rgb: &[u8]) -> Option<V4l2RawFrame> {
    let sw = usize::try_from(width).unwrap_or(0);
    let sh = usize::try_from(height).unwrap_or(0);
    if sw == 0 || sh == 0 || rgb.len() < sw.saturating_mul(sh).saturating_mul(3) {
        return None;
    }
    let out_width = width.clamp(1, MAX_PREVIEW_W);
    let out_height = height.clamp(1, MAX_PREVIEW_H);
    if out_width == width && out_height == height {
        return Some(V4l2RawFrame {
            width,
            height,
            rgb: rgb[..sw * sh * 3].to_vec(),
        });
    }
    let dw = usize::try_from(out_width).unwrap_or(1);
    let dh = usize::try_from(out_height).unwrap_or(1);
    let mut out = Vec::with_capacity(dw * dh * 3);
    for dy in 0..dh {
        let sy = (dy * sh) / dh;
        for dx in 0..dw {
            let sx = (dx * sw) / dw;
            let idx = (sy * sw + sx) * 3;
            out.extend_from_slice(&rgb[idx..idx + 3]);
        }
    }
    Some(V4l2RawFrame {
        width: out_width,
        height: out_height,
        rgb: out,
    })
}

/// Non-blocking `0o600` local Unix socket publisher allowing `vstrem` to preview frames owned by `vstrem-camd`.
pub struct CamdFrameRelay {
    socket_path: PathBuf,
    latest: Arc<Mutex<Option<V4l2RawFrame>>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl CamdFrameRelay {
    /// Binds a `0o600` Unix domain socket and spawns a non-blocking preview server loop.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::Camera`] if `socket_path` is not a socket or binding fails.
    pub fn bind(socket_path: &Path) -> Result<Self, AdapterError> {
        prepare_socket_path(socket_path)?;
        let listener = UnixListener::bind(socket_path)
            .map_err(|e| AdapterError::Camera(format!("bind {}: {e}", socket_path.display())))?;
        std::fs::set_permissions(socket_path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| AdapterError::Camera(format!("chmod 0600 relay socket: {e}")))?;
        listener
            .set_nonblocking(true)
            .map_err(|e| AdapterError::Camera(format!("set_nonblocking relay: {e}")))?;

        let latest = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let t_latest = Arc::clone(&latest);
        let t_stop = Arc::clone(&stop);
        let worker = std::thread::spawn(move || serve_relay_loop(&listener, &t_latest, &t_stop));
        Ok(Self {
            socket_path: socket_path.to_path_buf(),
            latest,
            stop,
            worker: Some(worker),
        })
    }

    /// Publishes the latest `RGB8` camera frame without blocking the tracking hot path.
    pub fn publish_rgb(&self, width: u32, height: u32, rgb: &[u8]) {
        let Some(preview) = downscale_rgb_preview(width, height, rgb) else {
            return;
        };
        if let Ok(mut slot) = self.latest.try_lock() {
            *slot = Some(preview);
        }
    }
}

impl Drop for CamdFrameRelay {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.worker.take()
            && handle.join().is_err()
        {
            tracing::debug!("camd_frame_relay_thread_panicked");
        }
        if let Ok(meta) = std::fs::symlink_metadata(&self.socket_path)
            && meta.file_type().is_socket()
            && let Err(err) = std::fs::remove_file(&self.socket_path)
        {
            tracing::trace!(error = %err, "relay_socket_already_removed");
        }
    }
}

fn serve_relay_loop(
    listener: &UnixListener,
    latest: &Mutex<Option<V4l2RawFrame>>,
    stop: &AtomicBool,
) {
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                if let Err(err) = handle_client_request(&mut stream, latest) {
                    tracing::trace!(error = %err, "relay_client_disconnected");
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(8));
            }
            Err(_) => break,
        }
    }
}

fn handle_client_request(
    stream: &mut UnixStream,
    latest: &Mutex<Option<V4l2RawFrame>>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_millis(50)))?;
    stream.set_write_timeout(Some(Duration::from_millis(50)))?;
    let mut req = [0_u8; 1];
    stream.read_exact(&mut req)?;
    if req[0] != FRAME_REQ_BYTE {
        return Ok(());
    }
    let snap = latest.lock().ok().and_then(|g| g.clone());
    if let Some(f) = snap {
        let len = u32::try_from(f.rgb.len()).unwrap_or(0);
        stream.write_all(&f.width.to_le_bytes())?;
        stream.write_all(&f.height.to_le_bytes())?;
        stream.write_all(&len.to_le_bytes())?;
        stream.write_all(&f.rgb)?;
    } else {
        stream.write_all(&[0_u8; 12])?;
    }
    Ok(())
}

/// Returns `true` when a live `CamdFrameRelay` Unix socket accepts connections at `socket_path`.
#[must_use]
pub fn probe_relay_socket(socket_path: &Path) -> bool {
    UnixStream::connect(socket_path).is_ok()
}

/// Requests the latest `RGB8` preview frame from a running `CamdFrameRelay` socket.
///
/// # Errors
///
/// Returns [`std::io::Error`] if the relay socket cannot be reached or read fails.
pub fn fetch_relay_frame(socket_path: &Path) -> Result<Option<V4l2RawFrame>, std::io::Error> {
    let mut stream = UnixStream::connect(socket_path)?;
    stream.set_read_timeout(Some(Duration::from_millis(100)))?;
    stream.set_write_timeout(Some(Duration::from_millis(100)))?;
    stream.write_all(&[FRAME_REQ_BYTE])?;
    let mut hdr = [0_u8; 12];
    stream.read_exact(&mut hdr)?;
    let width = u32::from_le_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]);
    let height = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]);
    let len = usize::try_from(u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]])).unwrap_or(0);
    if width == 0 || height == 0 || len == 0 || len > MAX_RELAY_BYTES {
        return Ok(None);
    }
    let mut rgb = vec![0_u8; len];
    stream.read_exact(&mut rgb)?;
    Ok(Some(V4l2RawFrame { width, height, rgb }))
}

#[cfg(test)]
mod tests {
    use super::{CamdFrameRelay, fetch_relay_frame, probe_relay_socket};

    #[test]
    fn relay_publishes_downscaled_rgb_frames_over_0600_socket() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("vstrem_relay_unit_{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let sock = dir.join("unit.sock");
        let relay = CamdFrameRelay::bind(&sock).map_err(|e| e.to_string())?;
        assert!(probe_relay_socket(&sock));
        assert!(
            fetch_relay_frame(&sock)
                .map_err(|e| e.to_string())?
                .is_none()
        );

        let payload = vec![90_u8; 640 * 480 * 3];
        relay.publish_rgb(640, 480, &payload);
        let frame = fetch_relay_frame(&sock)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "missing frame".to_owned())?;
        assert_eq!((frame.width, frame.height), (320, 240));
        assert_eq!(frame.rgb[0], 90);
        drop(relay);
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(())
    }
}
