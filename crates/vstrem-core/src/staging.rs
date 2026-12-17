//! Generic Safe-Stream Staging (`BroadcastStore<Config>`) separating on-air `live` from sandbox `staged`.

use smallvec::{SmallVec, smallvec};
use vstrem_domain::{AppEffect, AppEvent, AppState, RailShellState, StagingAction, StudioRoute};

use super::reducer::reduce;
use super::stage_diff::StageDiff;

/// Generic Safe-Stream Staging container separating on-air `live` state from sandbox `staged` edits.
#[derive(Debug, Clone)]
pub struct BroadcastStore<Config> {
    live: Config,
    staged: Config,
    shell: RailShellState,
}

impl<Config: PartialEq> PartialEq for BroadcastStore<Config> {
    fn eq(&self, other: &Self) -> bool {
        self.live == other.live && self.staged == other.staged && self.shell == other.shell
    }
}

impl<Config> BroadcastStore<Config> {
    /// Creates a synchronized store where `live` and `staged` start identical.
    #[must_use]
    pub fn new(initial: Config) -> Self
    where
        Config: Clone,
    {
        Self {
            staged: initial.clone(),
            live: initial,
            shell: RailShellState::default(),
        }
    }

    /// Returns the active on-air configuration broadcasted on `PipeWire` `DMA-BUF` and `Live PiP`.
    #[must_use]
    pub const fn live(&self) -> &Config {
        &self.live
    }

    /// Returns the sandbox draft configuration edited in non-`Live` views.
    #[must_use]
    pub const fn staged(&self) -> &Config {
        &self.staged
    }

    /// Returns the persistent Navigation Rail and shell chrome state.
    #[must_use]
    pub const fn shell(&self) -> &RailShellState {
        &self.shell
    }

    /// Switches the active 2-level studio route.
    pub const fn navigate(&mut self, route: StudioRoute) {
        self.shell.route = route;
    }

    /// Mutates persistent shell chrome state (virtual camera toggle, inspector collapse, theme, `PiP`).
    pub fn update_shell(&mut self, mutate: impl FnOnce(&mut RailShellState)) {
        mutate(&mut self.shell);
    }

    /// Returns the number of staged differences between `live` and `staged`.
    #[must_use]
    pub fn staged_diff_count(&self) -> usize
    where
        Config: StageDiff,
    {
        self.live.diff_count(&self.staged)
    }

    /// Returns `true` when `StagingCommitBar` should be displayed (`staged_diff_count() > 0`).
    #[must_use]
    pub fn has_staged_changes(&self) -> bool
    where
        Config: StageDiff,
    {
        self.staged_diff_count() > 0
    }

    /// Applies a configuration edit respecting Safe-Stream Staging rules:
    /// - In `LiveStudio`, mutates `live` directly and synchronizes `staged`.
    /// - In all other views, mutates `staged` only so the live stream stays undisturbed.
    pub fn apply_edit(&mut self, mutate: impl FnOnce(&mut Config)) -> SmallVec<[AppEffect; 4]>
    where
        Config: Clone,
    {
        if self.shell.route.is_direct_live() {
            mutate(&mut self.live);
            self.staged = self.live.clone();
            smallvec![AppEffect::UploadGpuState, AppEffect::NotifyIpcStateChanged]
        } else {
            mutate(&mut self.staged);
            SmallVec::new()
        }
    }

    /// Executes an atomic `StagingAction` (`DiscardDraft` or `CommitToLive`).
    pub fn apply_staging(&mut self, action: StagingAction) -> SmallVec<[AppEffect; 4]>
    where
        Config: Clone + StageDiff,
    {
        match action {
            StagingAction::DiscardDraft => {
                self.staged = self.live.clone();
                SmallVec::new()
            }
            StagingAction::CommitToLive => {
                if self.staged_diff_count() == 0 {
                    return SmallVec::new();
                }
                self.live = self.staged.clone();
                smallvec![
                    AppEffect::UploadGpuState,
                    AppEffect::SubmitPipeWireFrame,
                    AppEffect::NotifyIpcStateChanged,
                ]
            }
        }
    }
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
        let (next_staged, _) = reduce(&store.staged, event);
        store.staged = next_staged;
        SmallVec::new()
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        AmbianceSubView, AppEffect, AppEvent, AppState, DeltaTime, DomainError, StagingAction,
        StudioRoute, ThemeMode, UnitFloat, WindPhysicsState,
    };

    use super::{BroadcastStore, dispatch_event};

    #[test]
    fn live_edits_sync_and_staged_edits_isolate_until_commit_or_discard() {
        let mut store = BroadcastStore::new(WindPhysicsState::default());
        assert_eq!(store.staged_diff_count(), 0);
        assert!(!store.has_staged_changes());

        let live_fx = store.apply_edit(|w| w.enabled = true);
        assert_eq!(
            live_fx.as_slice(),
            &[AppEffect::UploadGpuState, AppEffect::NotifyIpcStateChanged]
        );
        assert!(store.live().enabled);
        assert!(store.staged().enabled);
        assert_eq!(store.staged_diff_count(), 0);

        store.navigate(StudioRoute::Ambiance(AmbianceSubView::Wind));
        store.update_shell(|shell| {
            shell.theme_mode = shell.theme_mode.toggle();
            shell.virtual_camera_enabled = true;
        });
        assert_eq!(store.shell().theme_mode, ThemeMode::SolarizedLight);
        assert!(store.shell().virtual_camera_enabled);

        let draft_fx = store.apply_edit(|w| {
            w.speed = UnitFloat::clamped(0.75);
            w.gust_strength = UnitFloat::clamped(0.4);
        });
        assert!(draft_fx.is_empty());
        assert!((store.live().speed.get()).abs() < f32::EPSILON);
        assert!((store.staged().speed.get() - 0.75).abs() < f32::EPSILON);
        assert_eq!(store.staged_diff_count(), 2);
        assert!(store.has_staged_changes());

        let discard_fx = store.apply_staging(StagingAction::DiscardDraft);
        assert!(discard_fx.is_empty());
        assert_eq!(store.staged_diff_count(), 0);
        assert!((store.staged().speed.get()).abs() < f32::EPSILON);

        assert!(store.apply_staging(StagingAction::CommitToLive).is_empty());

        let _ = store.apply_edit(|w| w.speed = UnitFloat::clamped(0.9));
        let commit_fx = store.apply_staging(StagingAction::CommitToLive);
        assert_eq!(
            commit_fx.as_slice(),
            &[
                AppEffect::UploadGpuState,
                AppEffect::SubmitPipeWireFrame,
                AppEffect::NotifyIpcStateChanged,
            ]
        );
        assert!((store.live().speed.get() - 0.9).abs() < f32::EPSILON);
        assert_eq!(store.staged_diff_count(), 0);
    }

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
}
