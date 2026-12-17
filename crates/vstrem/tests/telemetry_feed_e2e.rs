//! E2E test proving `GetTelemetryFeed` streams real `tracing` logs over a persistent `IpcClient`.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::sync::watch;
use vstrem::server::run_ipc_server;
use vstrem_ipc::{IpcClient, IpcCommand, IpcRequest, IpcResponse, TelemetryLogEntry};
use vstrem_telemetry::{
    LogLevel, OutputMode, TelemetryConfig, TelemetryReloadHandle, build_subscriber,
};

fn unique_socket_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let pid = std::process::id();
    PathBuf::from(format!("/tmp/vstrem-e2e-{label}-{pid}-{nanos}.sock"))
}

async fn wait_for_socket(path: &Path) -> Result<(), String> {
    for _ in 0..50 {
        if path.exists() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    Err("timed out waiting for Unix IPC socket".to_owned())
}

async fn fetch_feed(
    client: &mut IpcClient,
    since_seq: u64,
) -> Result<(Vec<TelemetryLogEntry>, u64), String> {
    let resp = client
        .send(&IpcRequest::new(IpcCommand::GetTelemetryFeed { since_seq }))
        .await
        .map_err(|e| e.to_string())?;
    let IpcResponse::TelemetryFeed {
        entries,
        latest_seq,
        ..
    } = resp
    else {
        return Err("expected TelemetryFeed response".to_owned());
    };
    Ok((entries, latest_seq))
}

fn spawn_test_server(
    socket_path: &Path,
    reload: &TelemetryReloadHandle,
    shutdown_rx: watch::Receiver<bool>,
) -> tokio::task::JoinHandle<std::io::Result<()>> {
    let server_socket = socket_path.to_path_buf();
    let server_reload = reload.clone();
    tokio::spawn(
        async move { run_ipc_server(&server_socket, Some(server_reload), shutdown_rx).await },
    )
}

#[tokio::test]
async fn persistent_telemetry_feed_streams_daemon_logs() -> Result<(), String> {
    let socket_path = unique_socket_path("feed");
    let config = TelemetryConfig::new(LogLevel::Info, OutputMode::ConsoleOnly);
    let (dispatch, reload) = build_subscriber(&config).map_err(|e| e.to_string())?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let server_task = spawn_test_server(&socket_path, &reload, shutdown_rx);

    wait_for_socket(&socket_path).await?;
    let mut client = IpcClient::connect(&socket_path)
        .await
        .map_err(|e| e.to_string())?;

    tracing::dispatcher::with_default(&dispatch, || {
        tracing::info!(port = 39539, "daemon_osc_started");
    });
    let (first, seq1) = fetch_feed(&mut client, 0).await?;
    assert!(
        first
            .iter()
            .any(|e| e.message.contains("daemon_osc_started"))
    );

    tracing::dispatcher::with_default(&dispatch, || {
        tracing::warn!("second_persistent_event");
    });
    let (second, seq2) = fetch_feed(&mut client, seq1).await?;
    assert!(seq2 > seq1);
    assert_eq!(second.len(), 1);
    assert!(second[0].message.contains("second_persistent_event"));

    shutdown_tx.send(true).map_err(|e| e.to_string())?;
    server_task
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    Ok(())
}
