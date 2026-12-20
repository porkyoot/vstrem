//! Central headless actor loop owning `BroadcastStore<AppState>`, `RuntimeMetrics`, and `DaemonLogRing`.

use vstrem_adapters::LoadedVrmAsset;
use vstrem_core::{BroadcastStore, dispatch_realtime_event};
use vstrem_domain::{AppEffect, AppEvent, AppState, DeltaTime, PipeWireTransportMode};
use vstrem_ipc::{IpcRequest, IpcResponse, RuntimeMetrics, TranslatedCommand, translate_command};
use vstrem_telemetry::{DaemonLogRing, FrameMetricsRing, TelemetryReloadHandle};

use crate::actor_ops::{
    TuiConsoleState, apply_live_events, apply_log_level, build_auto_toggle_prop,
    build_telemetry_feed, execute_actor_effects, handle_stage_commit, handle_stage_discard,
};
use crate::actor_vrm_async::AsyncVrmLoader;

/// Central headless actor bridging `vstrem-ipc`, OSC, peripherals, and Studio UI to `BroadcastStore<AppState>`.
pub struct HeadlessActor {
    pub(crate) store: BroadcastStore<AppState>,
    metrics: RuntimeMetrics,
    pub(crate) ring: FrameMetricsRing,
    reload_handle: Option<TelemetryReloadHandle>,
    log_ring: DaemonLogRing,
    pub(crate) pending_vrm: Option<LoadedVrmAsset>,
    pub(crate) async_vrm: AsyncVrmLoader,
    osc_window_s: f32,
    pub(crate) osc_window_pkts: u32,
    pub(crate) osc_pkt_per_s: u32,
    pub(crate) pipewire_mode: PipeWireTransportMode,
    /// Interactive filter, search query, and scrubbed export buffer for `screen-14`.
    pub tui: TuiConsoleState,
}

impl HeadlessActor {
    /// Creates a new headless actor with default [`AppState`] and an optional telemetry reload handle.
    #[must_use]
    pub fn new(reload_handle: Option<TelemetryReloadHandle>) -> Self {
        let log_ring = reload_handle
            .as_ref()
            .map_or_else(DaemonLogRing::default, |h| h.log_ring().clone());
        Self {
            store: BroadcastStore::new(AppState::default()),
            metrics: RuntimeMetrics::default(),
            ring: FrameMetricsRing::new(60),
            reload_handle,
            log_ring,
            pending_vrm: None,
            async_vrm: AsyncVrmLoader::default(),
            osc_window_s: 0.0,
            osc_window_pkts: 0,
            osc_pkt_per_s: 0,
            pipewire_mode: PipeWireTransportMode::Disconnected,
            tui: TuiConsoleState::default(),
        }
    }

    /// Returns the authoritative on-air [`AppState`] (`store.live()`).
    #[must_use]
    pub const fn state(&self) -> &AppState {
        self.store.live()
    }

    /// Returns a read-only reference to the underlying [`BroadcastStore<AppState>`].
    #[must_use]
    pub const fn store(&self) -> &BroadcastStore<AppState> {
        &self.store
    }

    /// Returns a mutable reference to the underlying [`BroadcastStore<AppState>`].
    pub const fn store_mut(&mut self) -> &mut BroadcastStore<AppState> {
        &mut self.store
    }

    /// Returns the shared [`DaemonLogRing`] and latest [`RuntimeMetrics`].
    #[must_use]
    pub const fn telemetry(&self) -> (&DaemonLogRing, RuntimeMetrics) {
        (&self.log_ring, self.metrics)
    }

    /// Takes the most recently loaded [`LoadedVrmAsset`] ready for GPU upload, if any.
    pub const fn take_pending_vrm(&mut self) -> Option<LoadedVrmAsset> {
        self.pending_vrm.take()
    }

    /// Updates the negotiated `PipeWire` transport mode and `metrics.pipewire_active`.
    pub const fn set_pipewire_mode(&mut self, mode: PipeWireTransportMode) {
        self.pipewire_mode = mode;
        self.metrics.pipewire_active = mode.is_active();
    }

    /// Advances the deterministic core simulation by `dt_s` seconds and updates FPS metrics.
    pub fn tick(&mut self, dt_s: f32) {
        self.async_vrm
            .poll_completed(&mut self.store, &mut self.pending_vrm);
        let Ok(dt) = DeltaTime::new(dt_s) else {
            return;
        };
        let effects = dispatch_realtime_event(&mut self.store, AppEvent::Tick(dt));
        if let Err(err) = execute_actor_effects(&mut self.store, &mut self.pending_vrm, &effects) {
            tracing::warn!(error = %err, "tick_effect_failed");
        }
        self.ring.push(dt_s * 1000.0);
        self.metrics.frame_time_ms = self.ring.average_frame_ms();
        self.metrics.fps = self.ring.average_fps();
        self.osc_window_s += dt_s;
        if self.osc_window_s >= 1.0 {
            self.osc_pkt_per_s = self.osc_window_pkts;
            self.osc_window_pkts = 0;
            self.osc_window_s = 0.0;
        }
    }

    /// Applies an external domain event (OSC/VMC/VRCFT, gamepad, `evdev`, screen color, or preview camera).
    pub fn apply_external_event(&mut self, event: AppEvent, from_osc: bool) {
        if from_osc {
            self.metrics.osc_packets_total = self.metrics.osc_packets_total.saturating_add(1);
            self.osc_window_pkts = self.osc_window_pkts.saturating_add(1);
        }
        let effects = dispatch_realtime_event(&mut self.store, event);
        if let Err(err) = execute_actor_effects(&mut self.store, &mut self.pending_vrm, &effects) {
            tracing::warn!(error = %err, "external_event_effect_failed");
        }
    }

    /// Processes a single validated [`IpcRequest`] and returns the corresponding [`IpcResponse`].
    pub fn handle_request(&mut self, request: IpcRequest) -> IpcResponse {
        match translate_command(request.command) {
            Err(err) => IpcResponse::Error {
                code: "invalid_command".to_owned(),
                message: err.to_string(),
            },
            Ok(TranslatedCommand::QueryStatus) => IpcResponse::Status {
                state: Box::new(self.store.live().clone()),
                metrics: self.metrics,
            },
            Ok(TranslatedCommand::GetTelemetryFeed { since_seq }) => {
                build_telemetry_feed(&self.log_ring, self.store.live(), self.metrics, since_seq)
            }
            Ok(TranslatedCommand::SetLogLevel { level, target }) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                apply_log_level(self.reload_handle.as_ref(), level, target.as_deref())
            }
            Ok(TranslatedCommand::StageCommit) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                handle_stage_commit(&mut self.store, &mut self.pending_vrm)
            }
            Ok(TranslatedCommand::StageDiscard) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                handle_stage_discard(&mut self.store)
            }
            Ok(TranslatedCommand::StudioNavigate(route)) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                self.store.navigate(route);
                IpcResponse::Ack {
                    applied_events: 1,
                    message: "navigated".to_owned(),
                }
            }
            Ok(TranslatedCommand::TogglePropAuto { id }) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                let ev = build_auto_toggle_prop(self.store.live(), id);
                run_live_ipc_events(
                    &mut self.store,
                    &mut self.pending_vrm,
                    vec![ev],
                    "prop_toggled",
                )
            }
            Ok(TranslatedCommand::Events(events)) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                run_live_ipc_events(&mut self.store, &mut self.pending_vrm, events, "applied")
            }
        }
    }
}

fn run_live_ipc_events(
    store: &mut BroadcastStore<AppState>,
    pending_vrm: &mut Option<LoadedVrmAsset>,
    events: Vec<AppEvent>,
    ok_msg: &str,
) -> IpcResponse {
    let mut exec = |st: &mut BroadcastStore<AppState>, fx: &[AppEffect]| {
        execute_actor_effects(st, pending_vrm, fx)
    };
    match apply_live_events(store, events, &mut exec) {
        Ok(count) => IpcResponse::Ack {
            applied_events: count,
            message: ok_msg.to_owned(),
        },
        Err(message) => IpcResponse::Error {
            code: "command_failed".to_owned(),
            message,
        },
    }
}

#[cfg(test)]
mod tests {
    use vstrem_core::dispatch_event;
    use vstrem_domain::{AmbianceSubView, AppEvent, StudioRoute};
    use vstrem_ipc::{IpcCommand, IpcRequest, IpcResponse};

    use super::HeadlessActor;

    #[test]
    fn actor_ticks_stages_and_streams_telemetry_feed() {
        let mut actor = HeadlessActor::new(None);
        actor.tick(0.016);
        actor.set_pipewire_mode(vstrem_domain::PipeWireTransportMode::CpuShmRgba);
        let cmd = IpcCommand::PropToggle {
            id: "mug".to_owned(),
            visible: None,
        };
        let ack = actor.handle_request(IpcRequest::new(cmd));
        assert!(matches!(
            ack,
            IpcResponse::Ack {
                applied_events: 1,
                ..
            }
        ));

        actor
            .store_mut()
            .navigate(StudioRoute::Ambiance(AmbianceSubView::Wind));
        let ev = AppEvent::SetReducedMotion(true);
        drop(dispatch_event(actor.store_mut(), ev));
        assert!(!actor.store().live().reduced_motion && actor.store().staged().reduced_motion);

        let head = glam::Quat::from_rotation_y(0.25);
        actor.apply_external_event(AppEvent::SetHeadRotation(head), true);
        assert_eq!(actor.store().live().motion.osc_head_target, head);
        assert_eq!(actor.store().staged().motion.osc_head_target, head);
        assert_eq!(actor.osc_window_pkts, 1);

        let commit_res = actor.handle_request(IpcRequest::new(IpcCommand::StageCommit));
        assert!(matches!(commit_res, IpcResponse::Ack { .. }));
        assert!(actor.store().live().reduced_motion);

        let (ring, _) = actor.telemetry();
        ring.push(vstrem_telemetry::LogLevel::Info, "vstrem", "feed_ok");
        let feed = actor.handle_request(IpcRequest::new(IpcCommand::GetTelemetryFeed {
            since_seq: 0,
        }));
        assert!(
            matches!(feed, IpcResponse::TelemetryFeed { entries, latest_seq: 1, .. } if entries.len() == 1)
        );
    }
}
