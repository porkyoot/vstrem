//! End-to-end integration test: `vstrem-camd --synthetic` -> UDP OSC/VMC -> `vstrem-adapters` -> `vstrem-core`.

use std::collections::BTreeSet;
use std::process::Command;
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};
use vstrem_adapters::run_osc_udp_listener;
use vstrem_core::reduce;
use vstrem_domain::{AppEvent, AppState, ArkitBlendshape, DeltaTime, OscStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum StreamSignal {
    Head,
    Neck,
    Blink,
    Jaw,
}

async fn collect_camd_events(
    rx: &mut mpsc::Receiver<AppEvent>,
) -> Result<(AppState, BTreeSet<StreamSignal>), Box<dyn std::error::Error>> {
    let mut state = AppState::default();
    let mut signals = BTreeSet::new();
    for _ in 0..700 {
        let Ok(Some(ev)) = tokio::time::timeout(Duration::from_millis(500), rx.recv()).await else {
            break;
        };
        match &ev {
            AppEvent::SetHeadRotation(_) => {
                signals.insert(StreamSignal::Head);
            }
            AppEvent::SetNeckRotation(_) => {
                signals.insert(StreamSignal::Neck);
            }
            AppEvent::SetBlendshape {
                shape: ArkitBlendshape::EyeBlinkLeft,
                ..
            } => {
                signals.insert(StreamSignal::Blink);
            }
            AppEvent::SetBlendshape {
                shape: ArkitBlendshape::JawOpen,
                ..
            } => {
                signals.insert(StreamSignal::Jaw);
            }
            _ => {}
        }
        (state, _) = reduce(&state, ev);
        if signals.len() == 4 {
            (state, _) = reduce(&state, AppEvent::Tick(DeltaTime::new(1.0 / 60.0)?));
        }
    }
    Ok((state, signals))
}

#[tokio::test]
async fn camd_synthetic_binary_streams_live_6dof_pose_and_blendshapes_into_core()
-> Result<(), Box<dyn std::error::Error>> {
    let probe = UdpSocket::bind("127.0.0.1:0").await?;
    let port = probe.local_addr()?.port();
    drop(probe);

    let (tx, mut rx) = mpsc::channel(256);
    let (shut_tx, shut_rx) = watch::channel(false);
    let listener = tokio::spawn(run_osc_udp_listener(port, tx, shut_rx));

    let ready = tokio::time::timeout(Duration::from_secs(2), rx.recv()).await?;
    assert!(matches!(
        ready,
        Some(AppEvent::SetOscStatus(OscStatus::Listening { .. }))
    ));

    let target = format!("127.0.0.1:{port}");
    let camd_bin = env!("CARGO_BIN_EXE_vstrem-camd");
    let camd_task = tokio::task::spawn_blocking(move || {
        Command::new(camd_bin)
            .args([
                "--synthetic",
                "--osc-target",
                &target,
                "--fps",
                "60",
                "--max-frames",
                "10",
            ])
            .status()
    });

    let (state, signals) = collect_camd_events(&mut rx).await?;
    assert!(camd_task.await??.success());
    assert!(shut_tx.send(true).is_ok());
    listener.await??;

    assert_eq!(signals.len(), 4);
    assert!(state.motion.head_rotation.is_normalized());
    assert!(state.motion.neck_rotation.is_normalized());
    assert!(state.expression.osc_eye_override_s > 0.0);
    assert!(
        state
            .expression
            .blendshapes
            .contains_key(&ArkitBlendshape::JawOpen)
    );
    Ok(())
}
