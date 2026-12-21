//! Integration tests for `vstrem-camd` passive debug Unix socket streaming (`--synthetic`).

use std::path::PathBuf;
use std::time::Duration;

use clap::Parser;
use tokio::net::UnixStream;
use vstrem_camd::{CamdArgs, run_camd};
use vstrem_ipc::read_camd_debug_frame;

#[tokio::test]
async fn synthetic_camd_streams_468_landmarks_and_test_pattern_to_debug_client()
-> Result<(), Box<dyn std::error::Error>> {
    let sock = PathBuf::from(format!(
        "/tmp/vstrem-camd-dbg-e2e-{}.sock",
        std::process::id()
    ));
    if sock.exists() {
        std::fs::remove_file(&sock)?;
    }
    let sock_str = sock.to_string_lossy().into_owned();
    let args = CamdArgs::parse_from([
        "vstrem-camd",
        "--synthetic",
        "--fps",
        "60",
        "--max-frames",
        "30",
        "--debug-socket",
        &sock_str,
    ]);
    let handle = tokio::spawn(async move { run_camd(&args).await });
    let mut stream = None;
    for _ in 0..80 {
        if let Ok(s) = UnixStream::connect(&sock).await {
            stream = Some(s);
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let mut client = stream.ok_or("failed to connect to camd debug socket")?;
    let frame =
        tokio::time::timeout(Duration::from_secs(3), read_camd_debug_frame(&mut client)).await??;
    assert!(frame.meta.face_tracked);
    assert_eq!(frame.meta.thumb_w, 320);
    assert_eq!(frame.meta.thumb_h, 240);
    assert_eq!(frame.landmarks_norm.len(), 468);
    assert_eq!(frame.rgb_thumb.len(), 320 * 240 * 3);
    drop(client);
    let stats = handle.await??;
    assert_eq!(stats.frames_processed, 30);
    assert!(!sock.exists());
    Ok(())
}
