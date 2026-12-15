//! Async Unix domain socket IPC server driving [`HeadlessActor`].

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use vstrem_ipc::{IpcResponse, read_request_frame, write_response_frame};
use vstrem_telemetry::TelemetryReloadHandle;

use super::actor::HeadlessActor;

const TICK_INTERVAL_MS: u64 = 16;
const TICK_DT_S: f32 = 0.016;

/// Binds a Unix domain socket at `socket_path` and runs the headless `vstrem` actor loop
/// until `shutdown` transitions to `true`.
///
/// # Errors
///
/// Returns [`std::io::Error`] if the Unix socket cannot be bound.
pub async fn run_ipc_server(
    socket_path: &Path,
    reload_handle: Option<TelemetryReloadHandle>,
    mut shutdown: watch::Receiver<bool>,
) -> std::io::Result<()> {
    prepare_socket_path(socket_path)?;
    let listener = UnixListener::bind(socket_path)?;
    tracing::info!(socket = %socket_path.display(), "vstrem_ipc_listening");

    let mut actor = HeadlessActor::new(reload_handle);
    let mut ticker = tokio::time::interval(Duration::from_millis(TICK_INTERVAL_MS));

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                actor.tick(TICK_DT_S);
            }
            accept_res = listener.accept() => {
                if let Ok((mut stream, _addr)) = accept_res {
                    let response = match read_request_frame(&mut stream).await {
                        Ok(req) => actor.handle_request(req),
                        Err(err) => IpcResponse::Error {
                            code: "frame_error".to_owned(),
                            message: err.to_string(),
                        },
                    };
                    if let Err(err) = write_response_frame(&mut stream, &response).await {
                        tracing::warn!(error = %err, "ipc_write_failed");
                    }
                }
            }
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
        }
    }

    cleanup_socket_path(socket_path);
    Ok(())
}

pub(crate) async fn handle_shared_ipc_stream(
    actor: &Arc<Mutex<HeadlessActor>>,
    mut stream: UnixStream,
) {
    let response = match read_request_frame(&mut stream).await {
        Ok(req) => actor.lock().map_or_else(
            |_| IpcResponse::Error {
                code: "lock_poisoned".to_owned(),
                message: "actor lock poisoned".to_owned(),
            },
            |mut guard| guard.handle_request(req),
        ),
        Err(err) => IpcResponse::Error {
            code: "frame_error".to_owned(),
            message: err.to_string(),
        },
    };
    if let Err(err) = write_response_frame(&mut stream, &response).await {
        tracing::warn!(error = %err, "ipc_write_failed");
    }
}

pub(crate) fn prepare_socket_path(socket_path: &Path) -> std::io::Result<()> {
    if socket_path.exists() {
        std::fs::remove_file(socket_path)?;
    }
    if let Some(parent) = socket_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

pub(crate) fn cleanup_socket_path(socket_path: &Path) {
    if socket_path.exists()
        && let Err(err) = std::fs::remove_file(socket_path)
    {
        tracing::warn!(error = %err, "socket_cleanup_failed");
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{cleanup_socket_path, prepare_socket_path};

    #[test]
    fn prepares_and_cleans_up_socket_path() -> std::io::Result<()> {
        let path = PathBuf::from(format!("/tmp/vstrem-prep-{}.sock", std::process::id()));
        prepare_socket_path(&path)?;
        std::fs::write(&path, b"")?;
        assert!(path.exists());
        cleanup_socket_path(&path);
        assert!(!path.exists());
        Ok(())
    }
}
