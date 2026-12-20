//! Helper operations for [`super::actor::HeadlessActor`] (log level reload, prop toggle, telemetry feed, IPC).

use std::path::Path;

use glam::{Quat, Vec3};
use vstrem_adapters::{LoadedVrmAsset, load_vrm_file};
use vstrem_core::{BroadcastStore, dispatch_realtime_event, dispatch_to_live};
use vstrem_domain::{AppEffect, AppEvent, AppState, AttachedProp, AvatarAssetPath, PropSlot};
use vstrem_ipc::{IpcResponse, RuntimeMetrics, TelemetryLogEntry};
use vstrem_telemetry::{DaemonLogRing, LogLevel, TelemetryReloadHandle};

use crate::actor_vrm_async::apply_loaded_vrm_asset;

pub fn build_auto_toggle_prop(state: &AppState, id: String) -> AppEvent {
    if let Some(existing) = state.props.props.get(&id) {
        AppEvent::ToggleProp {
            id,
            visible: !existing.visible,
        }
    } else {
        AppEvent::UpsertProp(AttachedProp {
            id,
            slot: PropSlot::Desk,
            local_offset: Vec3::ZERO,
            local_rotation: Quat::IDENTITY,
            scale: 1.0,
            visible: true,
        })
    }
}

pub fn build_telemetry_feed(
    log_ring: &DaemonLogRing,
    live_state: &AppState,
    metrics: RuntimeMetrics,
    since_seq: u64,
) -> IpcResponse {
    let (raw_entries, latest_seq) = log_ring.since(since_seq);
    let entries = raw_entries
        .into_iter()
        .map(|e| TelemetryLogEntry {
            seq: e.seq,
            timestamp: e.timestamp,
            level: e.level.as_directive().to_owned(),
            target: e.target,
            message: e.message,
        })
        .collect();
    IpcResponse::TelemetryFeed {
        state: Box::new(live_state.clone()),
        metrics,
        entries,
        latest_seq,
    }
}

pub fn apply_live_events(
    store: &mut BroadcastStore<AppState>,
    events: Vec<AppEvent>,
    execute: &mut impl FnMut(&mut BroadcastStore<AppState>, &[AppEffect]) -> Result<(), String>,
) -> Result<usize, String> {
    let mut applied = 0;
    for event in events {
        let effects = dispatch_to_live(store, event);
        applied += 1;
        execute(store, &effects)?;
    }
    Ok(applied)
}

pub fn execute_actor_effects(
    store: &mut BroadcastStore<AppState>,
    pending_vrm: &mut Option<LoadedVrmAsset>,
    effects: &[AppEffect],
) -> Result<(), String> {
    let mut first_err: Option<String> = None;
    for effect in effects {
        match effect {
            AppEffect::LoadVrmFromDisk(path) => {
                if let Err(err) = handle_vrm_load(store, pending_vrm, path)
                    && first_err.is_none()
                {
                    first_err = Some(err);
                }
            }
            AppEffect::EmitTelemetry(event) => {
                let key = vstrem_i18n::telemetry_key(*event);
                tracing::info!(i18n_key = key.ftl_id(), "core_telemetry_event");
            }
            AppEffect::NotifyIpcStateChanged => tracing::debug!("ipc_state_changed"),
            AppEffect::UploadGpuState | AppEffect::SubmitPipeWireFrame => {}
        }
    }
    first_err.map_or(Ok(()), Err)
}

fn handle_vrm_load(
    store: &mut BroadcastStore<AppState>,
    pending_vrm: &mut Option<LoadedVrmAsset>,
    path: &AvatarAssetPath,
) -> Result<(), String> {
    let fs_path = Path::new(path.as_str());
    match load_vrm_file(fs_path) {
        Ok(asset) => {
            apply_loaded_vrm_asset(store, pending_vrm, path, asset);
            Ok(())
        }
        Err(err) => {
            let msg = err.to_string();
            tracing::error!(path = path.as_str(), error = %msg, "vrm_avatar_load_failed");
            drop(dispatch_realtime_event(store, AppEvent::AvatarLoadFailed));
            Err(msg)
        }
    }
}

pub fn apply_log_level(
    reload_handle: Option<&TelemetryReloadHandle>,
    level_str: &str,
    target: Option<&str>,
) -> IpcResponse {
    let Some(level) = parse_telemetry_level(level_str) else {
        return IpcResponse::Error {
            code: "invalid_log_level".to_owned(),
            message: format!("unsupported log level `{level_str}`"),
        };
    };
    let Some(handle) = reload_handle else {
        return IpcResponse::Ack {
            applied_events: 0,
            message: format!("log_level={level_str} (no reload handle)"),
        };
    };
    let res = target.map_or_else(
        || handle.set_default_level(level),
        |t| handle.set_target_level(t, level),
    );
    match res {
        Ok(()) => IpcResponse::Ack {
            applied_events: 0,
            message: format!("log_level={level_str}"),
        },
        Err(err) => IpcResponse::Error {
            code: "log_reload_failed".to_owned(),
            message: err.to_string(),
        },
    }
}

fn parse_telemetry_level(level: &str) -> Option<LogLevel> {
    match level {
        "trace" => Some(LogLevel::Trace),
        "debug" => Some(LogLevel::Debug),
        "info" => Some(LogLevel::Info),
        "warn" => Some(LogLevel::Warn),
        "error" => Some(LogLevel::Error),
        _ => None,
    }
}

pub fn handle_stage_commit(
    store: &mut BroadcastStore<AppState>,
    pending_vrm: &mut Option<LoadedVrmAsset>,
) -> IpcResponse {
    let effects = store.apply_staging(vstrem_domain::StagingAction::CommitToLive);
    let count = effects.len();
    if let Err(err) = execute_actor_effects(store, pending_vrm, &effects) {
        tracing::warn!(error = %err, "stage_commit_effect_failed");
    }
    IpcResponse::Ack {
        applied_events: count,
        message: "stage_committed".to_owned(),
    }
}

pub fn handle_stage_discard(store: &mut BroadcastStore<AppState>) -> IpcResponse {
    drop(store.apply_staging(vstrem_domain::StagingAction::DiscardDraft));
    IpcResponse::Ack {
        applied_events: 0,
        message: "stage_discarded".to_owned(),
    }
}

/// UI state for the `screen-14` Kitty-compatible TUI log terminal.
#[derive(Debug, Clone, Default)]
pub struct TuiConsoleState {
    /// Active severity filter chip (`All`..`Error`).
    pub filter: vstrem_ui_layout::TuiLogFilterLevel,
    /// Live Regex/substring search query.
    pub search: String,
    /// Last exported scrubbed log text (`Export / Copy Scrubbed`).
    pub last_scrubbed_export: String,
}

impl TuiConsoleState {
    /// Exports retained logs scrubbed via [`vstrem_telemetry::scrub_sensitive_log_text`].
    pub fn export_scrubbed(&mut self, ring: &DaemonLogRing) -> String {
        let txt = ring.export_scrubbed_text();
        self.last_scrubbed_export.clone_from(&txt);
        txt
    }

    /// Applies `screen-14` TUI filter/search/export events and returns text to copy if requested.
    pub fn apply_ui_events(
        &mut self,
        ring: &DaemonLogRing,
        events: &[vstrem_adapters::ui_painter::UiInteractionEvent],
    ) -> Option<String> {
        use vstrem_adapters::ui_painter::UiInteractionEvent as Ev;
        use vstrem_i18n::{I18nKey, SystemI18nKey as Sys};
        let mut copy = None;
        for ev in events {
            match ev {
                Ev::TuiFilterSelected(_, lvl) => self.filter = *lvl,
                Ev::TuiSearchChanged(_, q) => self.search.clone_from(q),
                Ev::Clicked(
                    _,
                    I18nKey::System(
                        Sys::TuiExportScrubbed | Sys::TuiCopyAll | Sys::TuiCopySelected,
                    ),
                ) => {
                    copy = Some(self.export_scrubbed(ring));
                }
                _ => {}
            }
        }
        copy
    }
}

#[cfg(test)]
mod tests {
    use super::apply_log_level;

    #[test]
    fn validates_log_levels() {
        let ok = apply_log_level(None, "debug", None);
        assert!(matches!(ok, vstrem_ipc::IpcResponse::Ack { .. }));
        let err = apply_log_level(None, "nope", None);
        assert!(matches!(err, vstrem_ipc::IpcResponse::Error { .. }));
    }
}
