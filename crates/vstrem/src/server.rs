//! Async Unix domain socket IPC server driving [`HeadlessActor`].

use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Semaphore, watch};
use vstrem_ipc::{IpcError, IpcResponse, read_request_frame, write_response_frame};
use vstrem_telemetry::TelemetryReloadHandle;

use super::actor::HeadlessActor;

const TICK_INTERVAL_MS: u64 = 16;
const TICK_DT_S: f32 = 0.016;
pub(crate) const MAX_CONCURRENT_IPC_CLIENTS: usize = 32;
const IPC_CLIENT_IDLE_TIMEOUT: Duration = Duration::from_secs(30);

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
    let listener = bind_unix_listener(socket_path)?;
    tracing::info!(socket = %socket_path.display(), "vstrem_ipc_listening");

    let actor = Arc::new(Mutex::new(HeadlessActor::new(reload_handle)));
    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_IPC_CLIENTS));
    let mut ticker = tokio::time::interval(Duration::from_millis(TICK_INTERVAL_MS));

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                if let Ok(mut guard) = actor.lock() {
                    guard.tick(TICK_DT_S);
                }
            }
            accept_res = listener.accept() => {
                if let Ok((stream, _addr)) = accept_res {
                    spawn_ipc_connection(&actor, &semaphore, stream);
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

pub(crate) fn spawn_ipc_connection(
    actor: &Arc<Mutex<HeadlessActor>>,
    semaphore: &Arc<Semaphore>,
    stream: UnixStream,
) {
    let Ok(permit) = Arc::clone(semaphore).try_acquire_owned() else {
        tracing::warn!("ipc_client_limit_reached");
        return;
    };
    let actor = Arc::clone(actor);
    tokio::spawn(async move {
        let _permit = permit;
        handle_shared_ipc_stream(&actor, stream).await;
    });
}

pub(crate) fn bind_unix_listener(socket_path: &Path) -> std::io::Result<UnixListener> {
    prepare_socket_path(socket_path)?;
    let listener = UnixListener::bind(socket_path)?;
    std::fs::set_permissions(socket_path, std::fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

async fn handle_shared_ipc_stream(actor: &Arc<Mutex<HeadlessActor>>, mut stream: UnixStream) {
    loop {
        let Ok(req_res) =
            tokio::time::timeout(IPC_CLIENT_IDLE_TIMEOUT, read_request_frame(&mut stream)).await
        else {
            tracing::debug!("ipc_client_idle_timeout");
            break;
        };
        let response = match req_res {
            Ok(req) => actor.lock().map_or_else(
                |_| IpcResponse::Error {
                    code: "lock_poisoned".to_owned(),
                    message: "actor lock poisoned".to_owned(),
                },
                |mut guard| guard.handle_request(req),
            ),
            Err(IpcError::Io(ref err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(err) => {
                let err_resp = IpcResponse::Error {
                    code: "frame_error".to_owned(),
                    message: err.to_string(),
                };
                let _ = write_response_frame(&mut stream, &err_resp).await;
                break;
            }
        };
        if let Err(err) = write_response_frame(&mut stream, &response).await {
            tracing::warn!(error = %err, "ipc_write_failed");
            break;
        }
    }
}

fn prepare_socket_path(socket_path: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(socket_path) {
        Ok(meta) => {
            if !meta.file_type().is_socket() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::AlreadyExists,
                    format!(
                        "refusing to remove non-socket path: {}",
                        socket_path.display()
                    ),
                ));
            }
            std::fs::remove_file(socket_path)?;
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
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

    use super::{bind_unix_listener, cleanup_socket_path, prepare_socket_path};

    #[test]
    fn rejects_non_socket_file_and_sets_0600_on_socket() -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;

        let path = PathBuf::from(format!("/tmp/vstrem-prep-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        prepare_socket_path(&path)?;
        std::fs::write(&path, b"not-a-socket")?;
        let err = prepare_socket_path(&path);
        assert!(matches!(err, Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists));
        cleanup_socket_path(&path);
        assert!(!path.exists());

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()?;
        let _listener = rt.block_on(async { bind_unix_listener(&path) })?;
        let mode = std::fs::symlink_metadata(&path)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        cleanup_socket_path(&path);
        Ok(())
    }
}
