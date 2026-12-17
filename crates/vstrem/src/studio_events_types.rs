//! Shared action enum and `BroadcastStore` edit helper for Studio page event routers.

use vstrem_core::BroadcastStore;
use vstrem_domain::{AppEvent, AppState};

/// Outcome of routing a page-level click or scroll event against `BroadcastStore<AppState>`.
pub enum PageAction {
    /// Dispatch a pure [`AppEvent`] through `BroadcastStore`.
    Event(AppEvent),
    /// Mutated `BroadcastStore` directly via `apply_edit`.
    Applied,
    /// Action was not mapped to a domain mutation.
    Unhandled,
}

/// Applies a pure state mutation to `store` and returns [`PageAction::Applied`].
pub fn apply_store_edit(
    store: &mut BroadcastStore<AppState>,
    mutate: impl FnOnce(&mut AppState),
) -> PageAction {
    drop(store.apply_edit(mutate));
    PageAction::Applied
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::AppState;

    use super::{PageAction, apply_store_edit};

    #[test]
    fn apply_store_edit_mutates_store_and_returns_applied() {
        let mut store = BroadcastStore::new(AppState::default());
        let res = apply_store_edit(&mut store, |st| st.wind.enabled = true);
        assert!(matches!(res, PageAction::Applied));
        assert!(store.live().wind.enabled);
    }
}
