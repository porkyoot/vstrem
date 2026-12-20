//! Real localhost UDP OSC and Studio navigation/drag helpers for `gui_e2e_tracking_and_bones` (`206c`).

use glam::{Quat, Vec2, Vec3};
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_input::{StudioInputEvent, StudioKey, StudioModifiers, StudioPointerButton};
use vstrem_adapters::run_osc_udp_listener;
use vstrem_domain::{AppEvent, ArkitBlendshape, TrackedFaceFrame, UnitFloat, blendshape_index};
use vstrem_ipc::encode_vmc_frame_bytes;
use vstrem_ui_layout::ControlBounds;

use crate::e2e_harness::{click_at, control_point, find_control, press_key};

async fn send_vmc_udp_frame(port: u16, jaw_open: f32, head_yaw_deg: f32) -> Result<(), String> {
    let sender = UdpSocket::bind("127.0.0.1:0")
        .await
        .map_err(|e| e.to_string())?;
    let mut blendshapes = [UnitFloat::ZERO; 52];
    blendshapes[blendshape_index(ArkitBlendshape::JawOpen)] = UnitFloat::clamped(jaw_open);
    let frame = TrackedFaceFrame {
        timestamp_ms: 1,
        head_position: Vec3::ZERO,
        head_rotation: Quat::from_rotation_y(head_yaw_deg.to_radians()),
        neck_rotation: Quat::IDENTITY,
        left_eye_rotation: Quat::IDENTITY,
        right_eye_rotation: Quat::IDENTITY,
        blendshapes,
        confidence: UnitFloat::ONE,
    };
    let bytes = encode_vmc_frame_bytes(&frame).map_err(|e| e.to_string())?;
    sender
        .send_to(&bytes, ("127.0.0.1", port))
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Sends a real VMC/OSC UDP bundle (`JawOpen`, `Head` rotation) over localhost (`127.0.0.1:0`).
pub fn receive_real_udp_osc_events(
    jaw_open: f32,
    head_yaw_deg: f32,
) -> Result<Vec<AppEvent>, String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async move {
        let probe = UdpSocket::bind("127.0.0.1:0")
            .await
            .map_err(|e| e.to_string())?;
        let port = probe.local_addr().map_err(|e| e.to_string())?.port();
        drop(probe);
        let (tx, mut rx) = mpsc::channel(128);
        let (shut_tx, shut_rx) = watch::channel(false);
        let handle = tokio::spawn(run_osc_udp_listener(port, tx, shut_rx));
        let mut received = Vec::new();
        if let Ok(Some(first)) =
            tokio::time::timeout(std::time::Duration::from_millis(300), rx.recv()).await
        {
            received.push(first);
        }
        send_vmc_udp_frame(port, jaw_open, head_yaw_deg).await?;
        for _ in 0..80 {
            match tokio::time::timeout(std::time::Duration::from_millis(60), rx.recv()).await {
                Ok(Some(ev)) => received.push(ev),
                _ => break,
            }
        }
        shut_tx.send(true).map_err(|e| e.to_string())?;
        handle
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        Ok(received)
    })
}

/// Navigates to `Face -> CameraThresholds` (`screen-06`) via `Alt+3`.
pub fn open_face_screen_06(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<StudioFrameResult, String> {
    drop(driver.step_headless(actor, &[], 0.016)?);
    press_key(driver, actor, StudioKey::Digit(3), StudioModifiers::ALT)
}

/// Navigates to `Avatar -> BoneOffsets` (`screen-04`) via `Alt+2` + sub-navigation tab click.
pub fn open_avatar_screen_04(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<StudioFrameResult, String> {
    let f02 = press_key(driver, actor, StudioKey::Digit(2), StudioModifiers::ALT)?;
    let subnav = find_control(&f02.solved, 5004)?;
    click_at(driver, actor, control_point(subnav, 0.62, 0.5))
}

/// Drags the Magenta threshold cursor of a `GhostThresholdComparator` slider to `norm` in `[0.0, 1.0]`.
pub fn drag_ghost_threshold(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    ctrl: ControlBounds,
    norm: f32,
) -> Result<StudioFrameResult, String> {
    let track_min = ctrl.x + 128.0;
    let track_max = (ctrl.x + ctrl.width - 64.0).max(track_min + 40.0);
    let y = ctrl.y + 58.0;
    let target = Vec2::new(
        norm.clamp(0.0, 1.0)
            .mul_add(track_max - track_min, track_min),
        y,
    );
    let start = Vec2::new(0.5_f32.mul_add(track_max - track_min, track_min), y);
    drop(driver.step_headless(
        actor,
        &[
            StudioInputEvent::PointerMoved(start),
            StudioInputEvent::PointerButton {
                button: StudioPointerButton::Primary,
                pressed: true,
            },
        ],
        0.016,
    )?);
    drop(driver.step_headless(actor, &[StudioInputEvent::PointerMoved(target)], 0.016)?);
    drop(driver.step_headless(
        actor,
        &[StudioInputEvent::PointerButton {
            button: StudioPointerButton::Primary,
            pressed: false,
        }],
        0.016,
    )?);
    driver.step_headless(actor, &[], 0.016)
}

#[test]
fn real_udp_osc_roundtrip_receives_jaw_open_and_head_events() -> Result<(), String> {
    let events = receive_real_udp_osc_events(0.65, 15.0)?;
    assert!(events.iter().any(|e| matches!(
        e,
        AppEvent::SetBlendshape {
            shape: ArkitBlendshape::JawOpen,
            weight,
        } if (weight.get() - 0.65).abs() < 1e-4
    )));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AppEvent::SetHeadRotation(_)))
    );
    Ok(())
}
