//! Pure event dispatchers over [`BroadcastStore<AppState>`] for Studio UI, real-time tracking, and IPC.

use smallvec::SmallVec;
use vstrem_domain::{AppEffect, AppEvent, AppState};

use super::reducer::reduce;
use super::staging::BroadcastStore;

/// Returns `true` when `event` is a real-time tracking, peripheral, or tick input
/// that must update `live` and propagate to `staged` so the preview stays alive.
#[must_use]
pub const fn is_realtime_tracking_event(event: &AppEvent) -> bool {
    matches!(
        event,
        AppEvent::Tick(_)
            | AppEvent::AvatarLoaded { .. }
            | AppEvent::AvatarLoadFailed
            | AppEvent::SetHeadRotation(_)
            | AppEvent::SetNeckRotation(_)
            | AppEvent::SetLeftEyeRotation(_)
            | AppEvent::SetRightEyeRotation(_)
            | AppEvent::SetRootPose { .. }
            | AppEvent::SetOscStatus(_)
            | AppEvent::SetBlendshape { .. }
            | AppEvent::SetVrcftParam { .. }
            | AppEvent::SetScreenSample(_)
            | AppEvent::UpdatePeripheralRig(_)
    )
}

/// Dispatches an [`AppEvent`] through [`BroadcastStore<AppState>`]:
/// - `Tick` advances both `live` (on-air) and `staged` (sandbox preview).
/// - Non-tick events mutate `live` + sync `staged` in `LiveStudio`, or `staged` only elsewhere.
#[must_use]
pub fn dispatch_event(
    store: &mut BroadcastStore<AppState>,
    event: AppEvent,
) -> SmallVec<[AppEffect; 8]> {
    if matches!(event, AppEvent::Tick(_)) {
        let (next_live, effects) = reduce(&store.live, event.clone());
        let (next_staged, _) = reduce(&store.staged, event);
        store.live = next_live;
        store.staged = next_staged;
        return effects;
    }

    if store.shell.route.is_direct_live() {
        let (next_live, effects) = reduce(&store.live, event);
        store.live = next_live.clone();
        store.staged = next_live;
        effects
    } else {
        let (next_staged, effects) = reduce(&store.staged, event);
        store.staged = next_staged;
        effects
            .into_iter()
            .filter(|fx| matches!(fx, AppEffect::LoadVrmFromDisk(_)))
            .collect()
    }
}

/// Dispatches a real-time stream event (`Tick`, OSC/VMC/VRCFT, `gilrs`, `evdev`, screen color):
/// updates `live` and propagates tracking inputs to `staged` so the preview stays alive.
#[must_use]
pub fn dispatch_realtime_event(
    store: &mut BroadcastStore<AppState>,
    event: AppEvent,
) -> SmallVec<[AppEffect; 8]> {
    if is_realtime_tracking_event(&event) {
        let (next_live, effects) = reduce(&store.live, event.clone());
        let (next_staged, _) = reduce(&store.staged, event);
        store.live = next_live;
        store.staged = next_staged;
        effects
    } else {
        dispatch_event(store, event)
    }
}

/// Dispatches an authoritative external IPC/MCP command directly to `live`,
/// keeping `staged` synchronized when no staged draft differences exist.
#[must_use]
pub fn dispatch_to_live(
    store: &mut BroadcastStore<AppState>,
    event: AppEvent,
) -> SmallVec<[AppEffect; 8]> {
    let was_clean = !store.has_staged_changes();
    let (next_live, effects) = reduce(&store.live, event);
    store.live = next_live.clone();
    if was_clean {
        store.staged = next_live;
    }
    effects
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppEffect, AppEvent, AppState, DeltaTime, DomainError, StudioRoute};

    use super::{
        BroadcastStore, dispatch_event, dispatch_realtime_event, dispatch_to_live,
        is_realtime_tracking_event,
    };

    #[test]
    fn dispatch_event_handles_live_staged_and_tick() -> Result<(), DomainError> {
        let mut store = BroadcastStore::new(AppState::default());
        let fx_live = dispatch_event(&mut store, AppEvent::SetReducedMotion(true));
        assert_eq!(fx_live.as_slice(), &[AppEffect::NotifyIpcStateChanged]);
        assert!(store.live().reduced_motion);
        assert!(store.staged().reduced_motion);

        store.navigate(StudioRoute::SystemTelemetryTui);
        let fx_staged = dispatch_event(&mut store, AppEvent::SetReducedMotion(false));
        assert!(fx_staged.is_empty());
        assert!(store.live().reduced_motion);
        assert!(!store.staged().reduced_motion);
        assert_eq!(store.staged_diff_count(), 1);

        let tick_fx = dispatch_event(&mut store, AppEvent::Tick(DeltaTime::new(0.05)?));
        assert_eq!(
            tick_fx.as_slice(),
            &[AppEffect::UploadGpuState, AppEffect::SubmitPipeWireFrame]
        );
        assert!(store.live().motion.breathing_phase_rad > 0.0);
        assert!(store.staged().motion.breathing_phase_rad > 0.0);
        Ok(())
    }

    #[test]
    fn realtime_tracking_updates_live_and_staged_while_preserving_drafts() {
        let mut store = BroadcastStore::new(AppState::default());
        store.navigate(StudioRoute::SystemTelemetryTui);
        let _ = dispatch_event(&mut store, AppEvent::SetReducedMotion(true));
        assert!(store.staged().reduced_motion);
        assert!(!store.live().reduced_motion);

        let head = glam::Quat::from_rotation_y(0.35);
        assert!(is_realtime_tracking_event(&AppEvent::SetHeadRotation(head)));
        assert!(!is_realtime_tracking_event(&AppEvent::SetReducedMotion(
            false
        )));
        let fx = dispatch_realtime_event(&mut store, AppEvent::SetHeadRotation(head));
        assert_eq!(
            fx.as_slice(),
            &[AppEffect::UploadGpuState, AppEffect::NotifyIpcStateChanged]
        );
        assert_eq!(store.live().motion.osc_head_target, head);
        assert_eq!(store.staged().motion.osc_head_target, head);
        assert!(store.staged().reduced_motion);

        let _ = dispatch_realtime_event(&mut store, AppEvent::SetReducedMotion(false));
        assert!(!store.staged().reduced_motion);
        assert!(!store.live().reduced_motion);
    }

    #[test]
    fn dispatch_to_live_syncs_clean_store_and_preserves_dirty_staged() {
        let mut store = BroadcastStore::new(AppState::default());
        store.navigate(StudioRoute::SystemTelemetryTui);
        let fx_clean = dispatch_to_live(&mut store, AppEvent::SetReducedMotion(true));
        assert_eq!(fx_clean.as_slice(), &[AppEffect::NotifyIpcStateChanged]);
        assert!(store.live().reduced_motion);
        assert!(store.staged().reduced_motion);

        let _ = store.apply_edit(|s| s.wind.enabled = true);
        assert!(store.has_staged_changes());
        let _ = dispatch_to_live(&mut store, AppEvent::SetReducedMotion(false));
        assert!(!store.live().reduced_motion);
        assert!(store.staged().reduced_motion);
        assert!(store.staged().wind.enabled);
    }
}
