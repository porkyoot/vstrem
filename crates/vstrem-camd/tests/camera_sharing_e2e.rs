//! End-to-end TDD contract for single-owner camera delegation (`Lot 3.2` & `ADR-0006`).
//!
//! Verifies that `vstrem-camd` and `WebcamCapture` share camera frames via `CamdFrameRelay`
//! (`0o600` Unix socket) without double `V4L2` `mmap` locking on `/dev/videoN`.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use clap::Parser;
use vstrem_adapters::{
    AdapterError, CamdFrameRelay, V4l2DeviceLock, WebcamCapture, WebcamCaptureMode,
};
use vstrem_camd::cli::CamdArgs;
use vstrem_camd::runner::run_camd;

#[test]
fn v4l2_device_lock_prevents_double_mmap_acquisition() -> Result<(), AdapterError> {
    let lock_dir = std::env::temp_dir().join(format!("vstrem_v4l2_lock_{}", std::process::id()));
    std::fs::create_dir_all(&lock_dir).map_err(|e| AdapterError::Camera(e.to_string()))?;
    let fake_dev = lock_dir.join("video_fake0");

    let first = V4l2DeviceLock::acquire_in(&fake_dev, &lock_dir)?;
    let second = V4l2DeviceLock::acquire_in(&fake_dev, &lock_dir);
    assert!(
        matches!(second, Err(AdapterError::CameraBusy(_))),
        "second V4L2 mmap acquisition on the same device must fail explicitly"
    );

    drop(first);
    let reacquired = V4l2DeviceLock::acquire_in(&fake_dev, &lock_dir)?;
    drop(reacquired);
    std::fs::remove_dir_all(&lock_dir).map_err(|e| AdapterError::Camera(e.to_string()))?;
    Ok(())
}

#[test]
fn camd_frame_relay_enforces_0600_socket_and_refuses_regular_file() -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("vstrem_relay_sec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let regular_file = dir.join("not_a_socket.txt");
    std::fs::write(&regular_file, b"keep").map_err(|e| e.to_string())?;
    assert!(
        CamdFrameRelay::bind(&regular_file).is_err(),
        "relay must never unlink a non-socket regular file"
    );
    assert!(regular_file.is_file());

    let sock_path = dir.join("preview.sock");
    let relay = CamdFrameRelay::bind(&sock_path).map_err(|e| e.to_string())?;
    let meta = std::fs::metadata(&sock_path).map_err(|e| e.to_string())?;
    assert_eq!(meta.permissions().mode() & 0o777, 0o600);

    relay.publish_rgb(4, 4, &[200_u8; 4 * 4 * 3]);
    let cap = WebcamCapture::start_with_relay("/dev/video0", 64, 64, Some(&sock_path))?;
    assert_eq!(cap.mode(), WebcamCaptureMode::DelegatedRelay);

    let mut received = None;
    for _ in 0..40 {
        if let Some(frame) = cap.take_latest_frame() {
            received = Some(frame);
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let frame = received.ok_or_else(|| "expected delegated preview frame".to_owned())?;
    assert_eq!((frame.width, frame.height), (64, 64));
    assert_eq!(frame.rgba.len(), 64 * 64 * 4);
    assert_eq!(&frame.rgba[0..4], &[200, 200, 200, 255]);

    drop(cap);
    drop(relay);
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(())
}

#[tokio::test]
async fn camd_runner_publishes_live_preview_frames_without_v4l2_conflict() -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("vstrem_camd_share_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let sock_path = dir.join("camd-live.sock");
    let sock_arg = sock_path.display().to_string();

    let args = CamdArgs::parse_from([
        "vstrem-camd",
        "--synthetic",
        "--fps",
        "60",
        "--max-frames",
        "25",
        "--preview-socket",
        &sock_arg,
    ]);
    let camd_handle = tokio::spawn(async move { run_camd(&args).await });

    for _ in 0..50 {
        if Path::new(&sock_path).exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let cap = WebcamCapture::start_with_relay("/dev/video0", 96, 72, Some(&sock_path))?;
    assert_eq!(cap.mode(), WebcamCaptureMode::DelegatedRelay);
    let mut got_preview = false;
    for _ in 0..50 {
        if let Some(f) = cap.take_latest_frame() {
            assert_eq!((f.width, f.height), (96, 72));
            got_preview = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    drop(cap);
    let stats = camd_handle
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    assert!(
        got_preview,
        "WebcamCapture must receive delegated camd frames"
    );
    assert_eq!(stats.frames_processed, 25);
    Ok(())
}
