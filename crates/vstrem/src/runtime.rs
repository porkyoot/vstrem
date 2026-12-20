//! Full Stage 1.4 imperative runtime combining IPC, OSC UDP, peripherals, `wgpu`, and `PipeWire`.

use std::sync::{Arc, Mutex};

use tokio::sync::{Semaphore, mpsc, watch};
use vstrem_adapters::{EvdevZoneAdapter, GamepadAdapter, LoadedVrmAsset};
use vstrem_domain::{AppEvent, AppState, AvatarAssetPath};
use vstrem_telemetry::TelemetryReloadHandle;

use crate::actor::HeadlessActor;
use crate::runtime_pacing::{
    DEFAULT_FPS_CAP, HeadlessOutput, build_fps_ticker, init_optional_gpu, pending_osc_port_change,
    spawn_rebindable_osc,
};
pub use crate::runtime_pacing::{RuntimeConfig, frame_interval_for_fps_cap};
use crate::server::{
    MAX_CONCURRENT_IPC_CLIENTS, bind_unix_listener, cleanup_socket_path, spawn_ipc_connection,
};

struct LoopTimers {
    active_fps_cap: u16,
    ticker: tokio::time::Interval,
    active_osc_port: u16,
    osc_stop_tx: watch::Sender<bool>,
    osc_rx: mpsc::Receiver<AppEvent>,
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
    let mut headless_gpu = init_optional_gpu(&config, &actor).await;
    let mut inputs = InputAdapters::open();
    let mut timers = init_loop_timers(&config, &actor, &shutdown);

    loop {
        tokio::select! {
            _ = timers.ticker.tick() => {
                let dt_s = frame_interval_for_fps_cap(timers.active_fps_cap).as_secs_f32();
                step_frame(&actor, &mut headless_gpu, &mut inputs, dt_s);
                refresh_loop_timers(&config, &actor, &shutdown, &mut timers);
            }
            Some(ev) = timers.osc_rx.recv() => apply_to_actor(&actor, ev, true),
            Some(ev) = external_rx.recv() => apply_to_actor(&actor, ev, false),
            accept_res = listener.accept() => {
                if let Ok((stream, _)) = accept_res {
                    spawn_ipc_connection(&actor, &ipc_semaphore, stream);
                }
            }
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    if timers.osc_stop_tx.send(true).is_err() {
                        tracing::debug!("osc_listener_already_closed");
                    }
                    break;
                }
            }
        }
    }
    cleanup_socket_path(&config.socket_path);
    Ok(())
}

fn init_loop_timers(
    config: &RuntimeConfig,
    actor: &Arc<Mutex<HeadlessActor>>,
    shutdown: &watch::Receiver<bool>,
) -> LoopTimers {
    let active_fps_cap = actor
        .lock()
        .map_or(DEFAULT_FPS_CAP, |g| g.state().system.target_fps_cap);
    let (osc_stop_tx, osc_rx) = spawn_rebindable_osc(config.osc_bind, config.osc_port, shutdown);
    LoopTimers {
        active_fps_cap,
        ticker: build_fps_ticker(active_fps_cap),
        active_osc_port: config.osc_port,
        osc_stop_tx,
        osc_rx,
    }
}

fn refresh_loop_timers(
    config: &RuntimeConfig,
    actor: &Arc<Mutex<HeadlessActor>>,
    shutdown: &watch::Receiver<bool>,
    timers: &mut LoopTimers,
) {
    if let Ok(guard) = actor.lock() {
        let next_fps = guard.state().system.target_fps_cap;
        if next_fps != timers.active_fps_cap && next_fps > 0 {
            timers.active_fps_cap = next_fps;
            timers.ticker = build_fps_ticker(timers.active_fps_cap);
        }
    }
    if let Some(next_port) = pending_osc_port_change(actor, timers.active_osc_port) {
        if timers.osc_stop_tx.send(true).is_err() {
            tracing::debug!("osc_listener_already_closed");
        }
        timers.active_osc_port = next_port;
        let (tx, rx) = spawn_rebindable_osc(config.osc_bind, next_port, shutdown);
        timers.osc_stop_tx = tx;
        timers.osc_rx = rx;
        tracing::info!(port = next_port, "osc_udp_listener_rebound");
    }
}

/// Helper creating a shared [`HeadlessActor`] for runtime & preview coordination.
#[must_use]
pub fn create_shared_actor(
    reload_handle: Option<TelemetryReloadHandle>,
) -> Arc<Mutex<HeadlessActor>> {
    Arc::new(Mutex::new(HeadlessActor::new(reload_handle)))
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

fn apply_to_actor(actor: &Arc<Mutex<HeadlessActor>>, ev: AppEvent, from_osc: bool) {
    if let Ok(mut guard) = actor.lock() {
        guard.apply_external_event(ev, from_osc);
    }
}

struct FrameStepSnap {
    state: AppState,
    new_vrm: Option<LoadedVrmAsset>,
    vcam_on: bool,
}

fn advance_actor_frame(
    actor: &Arc<Mutex<HeadlessActor>>,
    headless_gpu: &mut Option<HeadlessOutput>,
    inputs: &mut InputAdapters,
    dt_s: f32,
) -> Option<FrameStepSnap> {
    let mut guard = actor.lock().ok()?;
    let rig = guard.state().peripheral_rig;
    if let Some(ev) = inputs.gamepad.poll(&rig) {
        guard.apply_external_event(ev, false);
    }
    if let Some(ev) = inputs.evdev.poll(&rig) {
        guard.apply_external_event(ev, false);
    }
    guard.tick(dt_s);
    let new_vrm = headless_gpu
        .is_some()
        .then(|| guard.take_pending_vrm())
        .flatten();
    let vcam_on = guard.store().shell().virtual_camera_enabled;
    if let Some(out) = headless_gpu.as_mut() {
        out.sink.set_enabled(vcam_on);
        guard.set_pipewire_mode(out.sink.mode());
    }
    Some(FrameStepSnap {
        state: guard.state().clone(),
        new_vrm,
        vcam_on,
    })
}

fn step_frame(
    actor: &Arc<Mutex<HeadlessActor>>,
    headless_gpu: &mut Option<HeadlessOutput>,
    inputs: &mut InputAdapters,
    dt_s: f32,
) {
    let Some(snap) = advance_actor_frame(actor, headless_gpu, inputs, dt_s) else {
        return;
    };
    let Some(out) = headless_gpu else {
        return;
    };
    if let Some(asset) = snap.new_vrm {
        out.renderer.load_avatar(asset);
    }
    if !snap.vcam_on || !out.sink.is_active() {
        return;
    }
    let Ok(f) = out.renderer.render_and_readback(&snap.state, dt_s) else {
        return;
    };
    if let Err(err) = out.sink.submit_rgba_frame(f.width, f.height, &f.rgba) {
        tracing::warn!(error = %err, "headless_pipewire_submit_failed");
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
        step_frame(&actor, &mut None, &mut InputAdapters::open(), 0.016);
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
