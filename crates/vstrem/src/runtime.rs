//! Full Stage 1.4 imperative runtime combining IPC, OSC UDP, peripherals, `wgpu`, and `PipeWire`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, watch};
use vstrem_adapters::{
    EvdevZoneAdapter, GamepadAdapter, PipeWireConfig, PipeWireVideoSink, RenderConfig,
    ScreenColorSampler, VrmRenderer, run_osc_udp_listener,
};
use vstrem_domain::{AppEvent, AvatarAssetPath};
use vstrem_ipc::{IpcResponse, read_request_frame, write_response_frame};
use vstrem_telemetry::TelemetryReloadHandle;

use crate::actor::HeadlessActor;
use crate::server::{cleanup_socket_path, prepare_socket_path};

const TICK_INTERVAL_MS: u64 = 16;
const TICK_DT_S: f32 = 0.016;

/// Runtime configuration for the live `vstrem` daemon.
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    /// Unix IPC socket path.
    pub socket_path: PathBuf,
    /// Optional `.vrm` avatar path loaded immediately at startup.
    pub avatar_path: Option<PathBuf>,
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
    prepare_socket_path(&config.socket_path)?;
    let listener = UnixListener::bind(&config.socket_path)?;
    if let Some(avatar_path) = &config.avatar_path {
        preload_avatar(&actor, avatar_path);
    }
    let mut osc_rx = spawn_osc_listener(config.osc_port, shutdown.clone());
    let mut headless_gpu = init_optional_gpu(&config, &actor).await;
    let mut inputs = InputAdapters::open();
    let mut ticker = tokio::time::interval(Duration::from_millis(TICK_INTERVAL_MS));

    loop {
        tokio::select! {
            _ = ticker.tick() => step_frame(&actor, &mut headless_gpu, &mut inputs),
            Some(ev) = osc_rx.recv() => apply_to_actor(&actor, ev, true),
            Some(ev) = external_rx.recv() => apply_to_actor(&actor, ev, false),
            accept_res = listener.accept() => {
                if let Ok((stream, _)) = accept_res {
                    handle_ipc_stream(&actor, stream).await;
                }
            }
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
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
    screen_sampler: ScreenColorSampler,
}

impl InputAdapters {
    fn open() -> Self {
        Self {
            gamepad: GamepadAdapter::open(),
            evdev: EvdevZoneAdapter::open(),
            screen_sampler: ScreenColorSampler::new(3),
        }
    }
}

fn spawn_osc_listener(port: u16, shutdown: watch::Receiver<bool>) -> mpsc::Receiver<AppEvent> {
    let (osc_tx, osc_rx) = mpsc::channel::<AppEvent>(128);
    tokio::spawn(async move {
        if let Err(err) = run_osc_udp_listener(port, osc_tx, shutdown).await {
            tracing::warn!(error = %err, "osc_udp_listener_failed");
        }
    });
    osc_rx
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

async fn handle_ipc_stream(actor: &Arc<Mutex<HeadlessActor>>, mut stream: UnixStream) {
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
        (guard.state().clone(), guard.take_pending_vrm())
    };
    if let Some(out) = headless_gpu {
        if let Some(asset) = new_vrm {
            out.renderer.load_avatar(asset);
        }
        render_headless_frame(out, actor, &state_snap, &mut inputs.screen_sampler);
    }
}

fn render_headless_frame(
    out: &mut HeadlessOutput,
    actor: &Arc<Mutex<HeadlessActor>>,
    state: &vstrem_domain::AppState,
    screen_sampler: &mut ScreenColorSampler,
) {
    let Ok(frame) = out.renderer.render_and_readback(state, TICK_DT_S) else {
        return;
    };
    if let Err(err) = out
        .sink
        .submit_rgba_frame(frame.width, frame.height, &frame.rgba)
    {
        tracing::warn!(error = %err, "headless_pipewire_submit_failed");
    }
    if let Some(sample_ev) = screen_sampler.sample_if_due(&frame.rgba) {
        apply_to_actor(actor, sample_ev, false);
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
    use super::create_shared_actor;

    #[test]
    fn creates_shared_actor_with_default_state() {
        let actor = create_shared_actor(None);
        if let Ok(guard) = actor.lock() {
            assert!(guard.state().avatar.is_none());
        }
    }
}
