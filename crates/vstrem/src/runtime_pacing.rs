//! Frame-rate cap pacing (`60`/`90`/`120` Hz) and headless GPU + `PipeWire` initialization.

use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use vstrem_adapters::{
    PipeWireConfig, PipeWireVideoSink, RenderConfig, VrmRenderer, run_osc_udp_listener_on,
};
use vstrem_domain::AppEvent;

use crate::actor::HeadlessActor;

pub const DEFAULT_FPS_CAP: u16 = 90;

/// Runtime configuration for the live `vstrem` daemon.
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    /// Unix IPC socket path.
    pub socket_path: PathBuf,
    /// Optional `.vrm` avatar path loaded immediately at startup.
    pub avatar_path: Option<PathBuf>,
    /// IP address to bind for OSC/VMC UDP packets (default `127.0.0.1`).
    pub osc_bind: IpAddr,
    /// UDP port for OSC/VMC tracking packets (default `39539`).
    pub osc_port: u16,
    /// Offscreen render width in pixels.
    pub width: u32,
    /// Offscreen render height in pixels.
    pub height: u32,
    /// Whether an external preview window owns GPU rendering (skips duplicate offscreen pass).
    pub external_preview: bool,
}

pub struct HeadlessOutput {
    pub renderer: VrmRenderer,
    pub sink: PipeWireVideoSink,
}

/// Computes the target frame interval [`Duration`] for a requested `target_fps_cap` (`60`/`90`/`120` Hz).
#[must_use]
pub const fn frame_interval_for_fps_cap(target_fps_cap: u16) -> Duration {
    let raw = if target_fps_cap == 0 {
        DEFAULT_FPS_CAP
    } else {
        target_fps_cap
    };
    let clamped = if raw < 15 {
        15
    } else if raw > 240 {
        240
    } else {
        raw
    };
    Duration::from_nanos(1_000_000_000 / (clamped as u64))
}

pub fn build_fps_ticker(fps_cap: u16) -> tokio::time::Interval {
    let mut interval = tokio::time::interval(frame_interval_for_fps_cap(fps_cap));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    interval
}

pub fn spawn_rebindable_osc(
    bind_ip: IpAddr,
    port: u16,
    parent_shutdown: &watch::Receiver<bool>,
) -> (watch::Sender<bool>, mpsc::Receiver<AppEvent>) {
    let (stop_tx, stop_rx) = watch::channel(*parent_shutdown.borrow());
    let (osc_tx, osc_rx) = mpsc::channel::<AppEvent>(128);
    tokio::spawn(async move {
        if let Err(err) = run_osc_udp_listener_on(bind_ip, port, osc_tx, stop_rx).await {
            tracing::warn!(port, error = %err, "osc_udp_listener_failed");
        }
    });
    (stop_tx, osc_rx)
}

pub fn pending_osc_port_change(actor: &Arc<Mutex<HeadlessActor>>, current: u16) -> Option<u16> {
    let next = actor.lock().ok()?.state().system.osc_in_port;
    (next != current && next >= 1024).then_some(next)
}

pub async fn init_optional_gpu(
    config: &RuntimeConfig,
    actor: &Arc<Mutex<HeadlessActor>>,
) -> Option<HeadlessOutput> {
    if config.external_preview {
        return None;
    }
    let mut sink = PipeWireVideoSink::open(PipeWireConfig {
        width: config.width,
        height: config.height,
        ..PipeWireConfig::default()
    });
    if let Ok(mut guard) = actor.lock() {
        sink.set_enabled(guard.store().shell().virtual_camera_enabled);
        guard.set_pipewire_mode(sink.mode());
    }
    match VrmRenderer::new_headless(RenderConfig {
        width: config.width,
        height: config.height,
    })
    .await
    {
        Ok(renderer) => Some(HeadlessOutput { renderer, sink }),
        Err(err) => {
            tracing::warn!(error = %err, "headless_wgpu_unavailable_running_core_only");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::frame_interval_for_fps_cap;

    #[test]
    fn clamps_and_converts_fps_caps_to_frame_intervals() {
        assert_eq!(frame_interval_for_fps_cap(0).as_millis(), 11);
        assert_eq!(frame_interval_for_fps_cap(5).as_millis(), 66);
        assert_eq!(frame_interval_for_fps_cap(60).as_millis(), 16);
        assert_eq!(frame_interval_for_fps_cap(120).as_millis(), 8);
        assert_eq!(frame_interval_for_fps_cap(500).as_millis(), 4);
    }
}
