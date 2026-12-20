//! Full Stage 1.4 imperative runtime combining IPC, OSC UDP, peripherals, `wgpu`, and `PipeWire`.

use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::{Semaphore, mpsc, watch};
use vstrem_adapters::{
    EvdevZoneAdapter, GamepadAdapter, PipeWireConfig, PipeWireVideoSink, RenderConfig, VrmRenderer,
    run_osc_udp_listener_on,
};
use vstrem_domain::{AppEvent, AvatarAssetPath};
use vstrem_telemetry::TelemetryReloadHandle;

use crate::actor::HeadlessActor;
use crate::server::{
    MAX_CONCURRENT_IPC_CLIENTS, bind_unix_listener, cleanup_socket_path, spawn_ipc_connection,
};

const TICK_INTERVAL_MS: u64 = 16;
const TICK_DT_S: f32 = 0.016;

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

/// Runs the full background `vstrem` runtime (Unix IPC + OSC UDP + gamepad/`evdev`/screen-color
/// + offscreen `wgpu` -> `PipeWire` when `external_preview` is `false`).
///
/// # Errors
///
/// Returns [`std::io::Error`] if the Unix IPC socket cannot be bound.
pub async fn run_runtime_loop(
    config: RuntimeConfig,
    actor: Arc<Mutex<HeadlessActor>>,
    mut external_rx: mpsc::Receiver<AppEvent>,
    mut shutdown: watch::Receiver<bool>,
) -> std::io::Result<()> {
    if let Some(avatar_path) = &config.avatar_path {
        preload_avatar(&actor, avatar_path);
    }
    let listener = bind_unix_listener(&config.socket_path)?;
    let ipc_semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_IPC_CLIENTS));
    let mut active_osc_port = config.osc_port;
    let (mut osc_stop_tx, mut osc_rx) =
        spawn_rebindable_osc(config.osc_bind, active_osc_port, &shutdown);
    let mut headless_gpu = init_optional_gpu(&config, &actor).await;
    let mut inputs = InputAdapters::open();
    let mut ticker = tokio::time::interval(Duration::from_millis(TICK_INTERVAL_MS));

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                step_frame(&actor, &mut headless_gpu, &mut inputs);
                if let Some(next_port) = pending_osc_port_change(&actor, active_osc_port) {
                    let _ = osc_stop_tx.send(true);
                    active_osc_port = next_port;
                    let (tx, rx) = spawn_rebindable_osc(config.osc_bind, active_osc_port, &shutdown);
                    osc_stop_tx = tx;
                    osc_rx = rx;
                    tracing::info!(port = active_osc_port, "osc_udp_listener_rebound");
                }
            }
            Some(ev) = osc_rx.recv() => apply_to_actor(&actor, ev, true),
            Some(ev) = external_rx.recv() => apply_to_actor(&actor, ev, false),
            accept_res = listener.accept() => {
                if let Ok((stream, _)) = accept_res {
                    spawn_ipc_connection(&actor, &ipc_semaphore, stream);
                }
            }
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    let _ = osc_stop_tx.send(true);
                    break;
                }
            }
        }
    }
    cleanup_socket_path(&config.socket_path);
    Ok(())
}

/// Helper creating a shared [`HeadlessActor`] for runtime & preview coordination.
#[must_use]
pub fn create_shared_actor(
    reload_handle: Option<TelemetryReloadHandle>,
) -> Arc<Mutex<HeadlessActor>> {
    Arc::new(Mutex::new(HeadlessActor::new(reload_handle)))
}

struct HeadlessOutput {
    renderer: VrmRenderer,
    sink: PipeWireVideoSink,
}

struct InputAdapters {
    gamepad: GamepadAdapter,
    evdev: EvdevZoneAdapter,
}

impl InputAdapters {
    fn open() -> Self {
        Self {
            gamepad: GamepadAdapter::open(),
            evdev: EvdevZoneAdapter::open(),
        }
    }
}

fn spawn_rebindable_osc(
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

fn pending_osc_port_change(actor: &Arc<Mutex<HeadlessActor>>, current: u16) -> Option<u16> {
    let next = actor.lock().ok()?.state().system.osc_in_port;
    (next != current && next >= 1024).then_some(next)
}

async fn init_optional_gpu(
    config: &RuntimeConfig,
    actor: &Arc<Mutex<HeadlessActor>>,
) -> Option<HeadlessOutput> {
    if config.external_preview {
        return None;
    }
    let sink = PipeWireVideoSink::open(PipeWireConfig {
        width: config.width,
        height: config.height,
        ..PipeWireConfig::default()
    });
    if let Ok(mut guard) = actor.lock() {
        guard.set_pipewire_active(sink.is_active());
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

fn apply_to_actor(actor: &Arc<Mutex<HeadlessActor>>, ev: AppEvent, from_osc: bool) {
    if let Ok(mut guard) = actor.lock() {
        guard.apply_external_event(ev, from_osc);
    }
}

fn step_frame(
    actor: &Arc<Mutex<HeadlessActor>>,
    headless_gpu: &mut Option<HeadlessOutput>,
    inputs: &mut InputAdapters,
) {
    let (state_snap, new_vrm) = {
        let Ok(mut guard) = actor.lock() else {
            return;
        };
        let rig = guard.state().peripheral_rig;
        if let Some(ev) = inputs.gamepad.poll(&rig) {
            guard.apply_external_event(ev, false);
        }
        if let Some(ev) = inputs.evdev.poll(&rig) {
            guard.apply_external_event(ev, false);
        }
        guard.tick(TICK_DT_S);
        let new_vrm = if headless_gpu.is_some() {
            guard.take_pending_vrm()
        } else {
            None
        };
        (guard.state().clone(), new_vrm)
    };
    if let Some(out) = headless_gpu {
        if let Some(asset) = new_vrm {
            out.renderer.load_avatar(asset);
        }
        let Ok(f) = out.renderer.render_and_readback(&state_snap, TICK_DT_S) else {
            return;
        };
        if let Err(err) = out.sink.submit_rgba_frame(f.width, f.height, &f.rgba) {
            tracing::warn!(error = %err, "headless_pipewire_submit_failed");
        }
    }
}

fn preload_avatar(actor: &Arc<Mutex<HeadlessActor>>, path: &std::path::Path) {
    match AvatarAssetPath::new(path.display().to_string()) {
        Ok(valid) => apply_to_actor(actor, AppEvent::LoadAvatarRequested(valid), false),
        Err(err) => {
            tracing::error!(path = %path.display(), error = %err, "invalid_cli_avatar_path");
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_adapters::build_synthetic_vrm_glb;

    use super::{InputAdapters, create_shared_actor, preload_avatar, step_frame};

    #[test]
    fn step_frame_in_external_preview_mode_preserves_pending_vrm() -> std::io::Result<()> {
        let tmp =
            std::path::PathBuf::from(format!("/tmp/vstrem-pending-{}.vrm", std::process::id()));
        std::fs::write(&tmp, build_synthetic_vrm_glb())?;
        let actor = create_shared_actor(None);
        preload_avatar(&actor, &tmp);
        step_frame(&actor, &mut None, &mut InputAdapters::open());
        let name = actor
            .lock()
            .ok()
            .and_then(|mut g| g.take_pending_vrm())
            .map(|a| a.metadata.name);
        std::fs::remove_file(&tmp)?;
        assert_eq!(name.as_deref(), Some("SyntheticTestVrm"));
        Ok(())
    }
}
