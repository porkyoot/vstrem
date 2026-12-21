//! Background Tokio Unix-socket client pumping `CamdDebugFrame`s only while active.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::net::UnixStream;
use tokio::sync::watch;
use vstrem_ipc::{CamdDebugFrame, read_camd_debug_frame};

const RECONNECT_BACKOFF: Duration = Duration::from_millis(350);
const IDLE_POLL_SLEEP: Duration = Duration::from_millis(80);

/// Background non-blocking Unix-socket client connecting ONLY while `screen-06` `Webcam` is active.
pub struct CamdDebugClient {
    active: Arc<AtomicBool>,
    latest: Arc<Mutex<Option<CamdDebugFrame>>>,
    shutdown_tx: watch::Sender<bool>,
}

impl CamdDebugClient {
    /// Spawns a lightweight background Tokio client targeting `socket_path`.
    #[must_use]
    pub fn spawn(socket_path: PathBuf) -> Self {
        let active = Arc::new(AtomicBool::new(false));
        let latest = Arc::new(Mutex::new(None));
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let bg_active = Arc::clone(&active);
        let bg_latest = Arc::clone(&latest);
        std::thread::spawn(move || {
            if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                rt.block_on(client_loop(socket_path, bg_active, bg_latest, shutdown_rx));
            }
        });
        Self {
            active,
            latest,
            shutdown_tx,
        }
    }

    /// Enables or disables passive socket interest (disconnects immediately when `false`).
    pub fn set_active(&self, enabled: bool) {
        self.active.store(enabled, Ordering::Release);
    }

    /// Non-blocking snapshot of the latest received debug frame (`try_lock`, never blocks UI).
    #[must_use]
    pub fn take_latest(&self) -> Option<CamdDebugFrame> {
        self.latest.try_lock().ok().and_then(|mut g| g.take())
    }
}

impl Drop for CamdDebugClient {
    fn drop(&mut self) {
        self.active.store(false, Ordering::Release);
        if self.shutdown_tx.send(true).is_err() {
            tracing::debug!("camd_debug_client_already_stopped");
        }
    }
}

async fn client_loop(
    socket_path: PathBuf,
    active: Arc<AtomicBool>,
    latest: Arc<Mutex<Option<CamdDebugFrame>>>,
    mut shutdown: watch::Receiver<bool>,
) {
    loop {
        if *shutdown.borrow() {
            break;
        }
        if !active.load(Ordering::Acquire) {
            tokio::select! {
                () = tokio::time::sleep(IDLE_POLL_SLEEP) => continue,
                _ = shutdown.changed() => continue,
            }
        }
        let Ok(stream) = UnixStream::connect(&socket_path).await else {
            tokio::select! {
                () = tokio::time::sleep(RECONNECT_BACKOFF) => continue,
                _ = shutdown.changed() => continue,
            }
        };
        pump_stream(stream, &active, &latest, &mut shutdown).await;
    }
}

async fn pump_stream(
    mut stream: UnixStream,
    active: &AtomicBool,
    latest: &Mutex<Option<CamdDebugFrame>>,
    shutdown: &mut watch::Receiver<bool>,
) {
    loop {
        if !active.load(Ordering::Acquire) || *shutdown.borrow() {
            break;
        }
        tokio::select! {
            res = read_camd_debug_frame(&mut stream) => {
                match res {
                    Ok(frame) => {
                        if let Ok(mut guard) = latest.lock() {
                            *guard = Some(frame);
                        }
                    }
                    Err(_) => break,
                }
            }
            () = tokio::time::sleep(IDLE_POLL_SLEEP) => {}
            _ = shutdown.changed() => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::CamdDebugClient;

    #[test]
    fn client_toggles_active_without_blocking() {
        let client = CamdDebugClient::spawn(PathBuf::from("/tmp/vstrem-nonexistent-dbg.sock"));
        client.set_active(false);
        assert!(client.take_latest().is_none());
    }
}
