//! Passive `0o600` Unix domain socket server streaming bounded `CamdDebugFrame`s on demand.
//!
//! When zero clients are connected, `has_subscribers()` returns `false` so the capture loop
//! performs zero RGB downsampling and zero serialization.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Semaphore, watch};
use vstrem_ipc::prepare_unix_socket_path;

use crate::error::CamdError;

const MAX_DEBUG_CLIENTS: usize = 4;
const CLIENT_WRITE_TIMEOUT: Duration = Duration::from_secs(2);

struct SubscriberGuard {
    counter: Arc<AtomicUsize>,
}

impl SubscriberGuard {
    fn new(counter: Arc<AtomicUsize>) -> Self {
        counter.fetch_add(1, Ordering::AcqRel);
        Self { counter }
    }
}

impl Drop for SubscriberGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Passive Unix socket debug broadcaster with latest-frame-wins semantics and zero backpressure.
pub struct CamdDebugServer {
    socket_path: PathBuf,
    client_count: Arc<AtomicUsize>,
    frame_tx: watch::Sender<Option<Arc<Vec<u8>>>>,
    shutdown_tx: watch::Sender<bool>,
}

impl CamdDebugServer {
    /// Binds a `0o600` Unix socket at `socket_path` and spawns the passive accept loop.
    ///
    /// # Errors
    ///
    /// Returns [`CamdError::Capture`] if the socket path is a non-socket file or cannot be bound.
    pub fn start(socket_path: PathBuf) -> Result<Self, CamdError> {
        prepare_unix_socket_path(&socket_path)
            .map_err(|e| CamdError::Capture(format!("debug socket prepare: {e}")))?;
        let listener = UnixListener::bind(&socket_path)
            .map_err(|e| CamdError::Capture(format!("debug socket bind: {e}")))?;
        std::fs::set_permissions(&socket_path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| CamdError::Capture(format!("debug socket chmod 0600: {e}")))?;

        let client_count = Arc::new(AtomicUsize::new(0));
        let (frame_tx, frame_rx) = watch::channel::<Option<Arc<Vec<u8>>>>(None);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let task_counter = Arc::clone(&client_count);
        tokio::spawn(run_accept_loop(
            listener,
            task_counter,
            frame_rx,
            shutdown_rx,
        ));
        tracing::info!(socket = %socket_path.display(), "camd_debug_socket_listening");

        Ok(Self {
            socket_path,
            client_count,
            frame_tx,
            shutdown_tx,
        })
    }

    /// Returns `true` when at least one debug client is currently connected.
    #[must_use]
    pub fn has_subscribers(&self) -> bool {
        self.client_count.load(Ordering::Acquire) > 0
    }

    /// Publishes an already-encoded debug frame into the 1-slot latest-frame-wins channel.
    pub fn publish_encoded(&self, encoded: Vec<u8>) {
        if self.frame_tx.send(Some(Arc::new(encoded))).is_err() {
            tracing::debug!("camd_debug_watch_closed");
        }
    }

    /// Returns the bound Unix socket path.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// Signals the accept loop to stop and removes the Unix socket file from disk.
    pub fn shutdown(self) {
        if self.shutdown_tx.send(true).is_err() {
            tracing::debug!("camd_debug_shutdown_already_closed");
        }
        cleanup_socket_path(&self.socket_path);
    }
}

impl Drop for CamdDebugServer {
    fn drop(&mut self) {
        if self.shutdown_tx.send(true).is_err() {
            tracing::debug!("camd_debug_drop_already_closed");
        }
        cleanup_socket_path(&self.socket_path);
    }
}

async fn run_accept_loop(
    listener: UnixListener,
    client_count: Arc<AtomicUsize>,
    frame_rx: watch::Receiver<Option<Arc<Vec<u8>>>>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let semaphore = Arc::new(Semaphore::new(MAX_DEBUG_CLIENTS));
    loop {
        tokio::select! {
            accept_res = listener.accept() => {
                if let Ok((stream, _)) = accept_res
                    && let Ok(permit) = Arc::clone(&semaphore).try_acquire_owned()
                {
                    let guard = SubscriberGuard::new(Arc::clone(&client_count));
                    let rx = frame_rx.clone();
                    let shut = shutdown_rx.clone();
                    tokio::spawn(async move {
                        let _permit = permit;
                        let _guard = guard;
                        serve_debug_client(stream, rx, shut).await;
                    });
                }
            }
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
            }
        }
    }
}

async fn serve_debug_client(
    mut stream: UnixStream,
    mut frame_rx: watch::Receiver<Option<Arc<Vec<u8>>>>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    loop {
        tokio::select! {
            changed = frame_rx.changed() => {
                if changed.is_err() {
                    break;
                }
                let maybe_bytes = frame_rx.borrow_and_update().clone();
                if let Some(bytes) = maybe_bytes {
                    let write_res = tokio::time::timeout(
                        CLIENT_WRITE_TIMEOUT,
                        stream.write_all(&bytes),
                    )
                    .await;
                    if !matches!(write_res, Ok(Ok(()))) {
                        break;
                    }
                }
            }
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
            }
        }
    }
}

fn cleanup_socket_path(socket_path: &Path) {
    if socket_path.exists()
        && let Err(err) = std::fs::remove_file(socket_path)
    {
        tracing::warn!(error = %err, "camd_debug_socket_cleanup_failed");
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vstrem_ipc::prepare_unix_socket_path;

    use super::{CamdDebugServer, cleanup_socket_path};

    #[tokio::test]
    async fn binds_0600_socket_rejects_non_socket_and_cleans_up()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::os::unix::fs::PermissionsExt;

        let path = PathBuf::from(format!(
            "/tmp/vstrem-camd-dbg-u-{}.sock",
            std::process::id()
        ));
        cleanup_socket_path(&path);
        std::fs::write(&path, b"not-a-socket")?;
        assert!(prepare_unix_socket_path(&path).is_err());
        cleanup_socket_path(&path);

        let srv = CamdDebugServer::start(path.clone())?;
        assert!(!srv.has_subscribers());
        assert_eq!(srv.socket_path(), path.as_path());
        let mode = std::fs::symlink_metadata(&path)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        srv.shutdown();
        assert!(!path.exists());
        Ok(())
    }
}
