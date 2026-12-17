//! Central headless actor loop owning `AppState`, `RuntimeMetrics`, and `TelemetryReloadHandle`.

use std::path::Path;

use vstrem_adapters::{LoadedVrmAsset, load_vrm_file};
use vstrem_core::reduce;
use vstrem_domain::{AppEffect, AppEvent, AppState, AvatarAssetPath, DeltaTime};
use vstrem_ipc::{IpcRequest, IpcResponse, RuntimeMetrics, TranslatedCommand, translate_command};
use vstrem_telemetry::{FrameMetricsRing, TelemetryReloadHandle};

use crate::actor_ops::{apply_log_level, build_auto_toggle_prop};

/// Central headless actor bridging `vstrem-ipc`, OSC, and peripherals to pure `vstrem-core::reduce`.
pub struct HeadlessActor {
    state: AppState,
    metrics: RuntimeMetrics,
    ring: FrameMetricsRing,
    reload_handle: Option<TelemetryReloadHandle>,
    pending_vrm: Option<LoadedVrmAsset>,
}

impl HeadlessActor {
    /// Creates a new headless actor with default [`AppState`] and an optional telemetry reload handle.
    #[must_use]
    pub fn new(reload_handle: Option<TelemetryReloadHandle>) -> Self {
        Self {
            state: AppState::default(),
            metrics: RuntimeMetrics::default(),
            ring: FrameMetricsRing::new(60),
            reload_handle,
            pending_vrm: None,
        }
    }

    /// Returns a read-only reference to the current deterministic [`AppState`].
    #[must_use]
    pub const fn state(&self) -> &AppState {
        &self.state
    }

    /// Takes the most recently loaded [`LoadedVrmAsset`] ready for GPU upload, if any.
    pub const fn take_pending_vrm(&mut self) -> Option<LoadedVrmAsset> {
        self.pending_vrm.take()
    }

    /// Updates the `PipeWire` active telemetry flag reported by `status`.
    pub const fn set_pipewire_active(&mut self, active: bool) {
        self.metrics.pipewire_active = active;
    }

    /// Advances the deterministic core simulation by `dt_s` seconds and updates FPS metrics.
    pub fn tick(&mut self, dt_s: f32) {
        let Ok(dt) = DeltaTime::new(dt_s) else {
            return;
        };
        let (next, _effects) = reduce(&self.state, AppEvent::Tick(dt));
        self.state = next;
        self.ring.push(dt_s * 1000.0);
        self.metrics.frame_time_ms = self.ring.average_frame_ms();
        self.metrics.fps = self.ring.average_fps();
    }

    /// Applies an external domain event (OSC, gamepad, `evdev`, screen color, or preview camera).
    pub fn apply_external_event(&mut self, event: AppEvent, from_osc: bool) {
        if from_osc {
            self.metrics.osc_packets_total = self.metrics.osc_packets_total.saturating_add(1);
        }
        let (next, effects) = reduce(&self.state, event);
        self.state = next;
        if let Err(err) = self.execute_effects(&effects) {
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
                state: Box::new(self.state.clone()),
                metrics: self.metrics,
            },
            Ok(TranslatedCommand::SetLogLevel { level, target }) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                apply_log_level(self.reload_handle.as_ref(), level, target.as_deref())
            }
            Ok(TranslatedCommand::TogglePropAuto { id }) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                let event = build_auto_toggle_prop(&self.state, id);
                match self.apply_events(vec![event]) {
                    Ok(count) => IpcResponse::Ack {
                        applied_events: count,
                        message: "prop_toggled".to_owned(),
                    },
                    Err(message) => IpcResponse::Error {
                        code: "command_failed".to_owned(),
                        message,
                    },
                }
            }
            Ok(TranslatedCommand::Events(events)) => {
                self.metrics.ipc_commands_total = self.metrics.ipc_commands_total.saturating_add(1);
                match self.apply_events(events) {
                    Ok(count) => IpcResponse::Ack {
                        applied_events: count,
                        message: "applied".to_owned(),
                    },
                    Err(message) => IpcResponse::Error {
                        code: "vrm_load_failed".to_owned(),
                        message,
                    },
                }
            }
        }
    }

    fn apply_events(&mut self, events: Vec<AppEvent>) -> Result<usize, String> {
        let mut applied = 0;
        for event in events {
            let (next, effects) = reduce(&self.state, event);
            self.state = next;
            applied += 1;
            self.execute_effects(&effects)?;
        }
        Ok(applied)
    }

    fn execute_effects(&mut self, effects: &[AppEffect]) -> Result<(), String> {
        let mut first_err: Option<String> = None;
        for effect in effects {
            match effect {
                AppEffect::LoadVrmFromDisk(path) => {
                    if let Err(err) = self.handle_vrm_load(path)
                        && first_err.is_none()
                    {
                        first_err = Some(err);
                    }
                }
                AppEffect::EmitTelemetry(event) => {
                    let key = vstrem_i18n::telemetry_key(*event);
                    tracing::info!(i18n_key = key.ftl_id(), "core_telemetry_event");
                }
                AppEffect::NotifyIpcStateChanged => {
                    tracing::debug!("ipc_state_changed");
                }
                AppEffect::UploadGpuState | AppEffect::SubmitPipeWireFrame => {}
            }
        }
        first_err.map_or(Ok(()), Err)
    }

    fn handle_vrm_load(&mut self, path: &AvatarAssetPath) -> Result<(), String> {
        let fs_path = Path::new(path.as_str());
        match load_vrm_file(fs_path) {
            Ok(asset) => {
                let metadata = asset.metadata.clone();
                self.pending_vrm = Some(asset);
                let (next, _) = reduce(
                    &self.state,
                    AppEvent::AvatarLoaded {
                        path: path.clone(),
                        metadata,
                    },
                );
                self.state = next;
                tracing::info!(path = path.as_str(), "vrm_avatar_loaded");
                Ok(())
            }
            Err(err) => {
                let msg = err.to_string();
                tracing::error!(path = path.as_str(), error = %msg, "vrm_avatar_load_failed");
                let (next, _) = reduce(&self.state, AppEvent::AvatarLoadFailed);
                self.state = next;
                Err(msg)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_ipc::{IpcCommand, IpcRequest, IpcResponse};

    use super::HeadlessActor;

    #[test]
    fn actor_ticks_and_handles_status_and_prop_toggle() {
        let mut actor = HeadlessActor::new(None);
        actor.tick(0.016);
        actor.set_pipewire_active(true);
        let ack = actor.handle_request(IpcRequest::new(IpcCommand::PropToggle {
            id: "mug".to_owned(),
            visible: None,
        }));
        assert!(matches!(
            ack,
            IpcResponse::Ack {
                applied_events: 1,
                ..
            }
        ));
        let status = actor.handle_request(IpcRequest::new(IpcCommand::GetStatus));
        assert!(matches!(
            status,
            IpcResponse::Status { metrics, .. } if metrics.fps > 0.0 && metrics.pipewire_active
        ));
    }
}
