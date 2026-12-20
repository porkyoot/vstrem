//! Studio keyboard shortcuts (`Alt+1..6`, `Ctrl+B`/`[`, `F1..F4`, `R`, `Ctrl+Enter`/`Esc`, `Tab`).

use vstrem_adapters::ui_painter::UiInteractionEvent;
use vstrem_core::{BroadcastStore, dispatch_event};
use vstrem_domain::{
    AppEffect, AppEvent, AppState, CameraPresetSlot, NavDestination, StagingAction, StudioRoute,
};
use vstrem_ui_layout::{ControlBounds, SolvedLayout, ZLayer};

use crate::studio_events::dispatch_studio_ui_events;
use crate::studio_input_types::{StudioKey, StudioKeyPress};

/// Executes a Studio keyboard shortcut against `store` and keyboard focus state.
pub fn handle_studio_key(
    store: &mut BroadcastStore<AppState>,
    solved: &SolvedLayout,
    focus_idx: &mut Option<usize>,
    press: StudioKeyPress,
) -> Vec<AppEffect> {
    if let Some(effects) = handle_nav_and_camera_key(store, press) {
        return effects;
    }
    match press.key {
        StudioKey::Enter if press.mods.ctrl() => commit_if_staged(store),
        StudioKey::Escape => discard_if_staged(store),
        StudioKey::Tab => {
            cycle_focus(solved, focus_idx, press.mods.shift());
            Vec::new()
        }
        StudioKey::Space | StudioKey::Enter => activate_focused(store, solved, *focus_idx),
        _ => Vec::new(),
    }
}

fn handle_nav_and_camera_key(
    store: &mut BroadcastStore<AppState>,
    press: StudioKeyPress,
) -> Option<Vec<AppEffect>> {
    match press.key {
        StudioKey::Digit(n) if press.mods.alt() => {
            if let Some(dest) = destination_for_digit(n) {
                store.navigate(StudioRoute::default_for(dest));
            }
            Some(Vec::new())
        }
        StudioKey::KeyB if press.mods.ctrl() => Some(toggle_inspector(store)),
        StudioKey::LeftBracket => Some(toggle_inspector(store)),
        StudioKey::KeyR => Some(
            dispatch_event(store, AppEvent::ResetCamera)
                .into_iter()
                .collect(),
        ),
        StudioKey::Function(n) => Some(recall_function_preset(store, n)),
        _ => None,
    }
}

const fn destination_for_digit(n: u8) -> Option<NavDestination> {
    match n {
        1 => Some(NavDestination::Live),
        2 => Some(NavDestination::Avatar),
        3 => Some(NavDestination::Face),
        4 => Some(NavDestination::Ambiance),
        5 => Some(NavDestination::PropsFx),
        6 => Some(NavDestination::System),
        _ => None,
    }
}

fn toggle_inspector(store: &mut BroadcastStore<AppState>) -> Vec<AppEffect> {
    store.update_shell(|s| s.inspector_collapsed = !s.inspector_collapsed);
    Vec::new()
}

fn recall_function_preset(store: &mut BroadcastStore<AppState>, n: u8) -> Vec<AppEffect> {
    let slot = match n {
        1 => CameraPresetSlot::Slot1,
        2 => CameraPresetSlot::Slot2,
        3 => CameraPresetSlot::Slot3,
        4 => CameraPresetSlot::Slot4,
        _ => return Vec::new(),
    };
    dispatch_event(store, AppEvent::SelectCameraPreset(slot))
        .into_iter()
        .collect()
}

fn commit_if_staged(store: &mut BroadcastStore<AppState>) -> Vec<AppEffect> {
    if store.has_staged_changes() {
        store
            .apply_staging(StagingAction::CommitToLive)
            .into_iter()
            .collect()
    } else {
        Vec::new()
    }
}

fn discard_if_staged(store: &mut BroadcastStore<AppState>) -> Vec<AppEffect> {
    if store.has_staged_changes() {
        store
            .apply_staging(StagingAction::DiscardDraft)
            .into_iter()
            .collect()
    } else {
        Vec::new()
    }
}

fn chrome_controls(solved: &SolvedLayout) -> Vec<&ControlBounds> {
    solved
        .controls
        .iter()
        .filter(|c| c.z_layer == ZLayer::Chrome)
        .collect()
}

fn cycle_focus(solved: &SolvedLayout, focus_idx: &mut Option<usize>, reverse: bool) {
    let list = chrome_controls(solved);
    if list.is_empty() {
        *focus_idx = None;
        return;
    }
    let len = list.len();
    *focus_idx = Some(match *focus_idx {
        None if reverse => len - 1,
        None => 0,
        Some(i) if reverse => (i + len - 1) % len,
        Some(i) => (i + 1) % len,
    });
}

fn activate_focused(
    store: &mut BroadcastStore<AppState>,
    solved: &SolvedLayout,
    focus_idx: Option<usize>,
) -> Vec<AppEffect> {
    let Some(idx) = focus_idx else {
        return Vec::new();
    };
    let list = chrome_controls(solved);
    let Some(ctrl) = list.get(idx) else {
        return Vec::new();
    };
    dispatch_studio_ui_events(store, &[UiInteractionEvent::Clicked(ctrl.id, ctrl.label)])
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppState, NavDestination, StudioRoute};
    use vstrem_ui_layout::SolvedLayout;

    use super::handle_studio_key;
    use crate::studio_input_types::{StudioKey, StudioKeyPress, StudioModifiers};

    #[test]
    fn alt_digits_ctrl_b_and_f_keys_drive_studio_state() {
        let mut store = BroadcastStore::new(AppState::default());
        let empty = SolvedLayout {
            root_size: (1600.0, 1000.0),
            controls: Vec::new(),
            surfaces: Vec::new(),
            anatomy: std::collections::BTreeMap::new(),
        };
        let mut focus = None;
        drop(handle_studio_key(
            &mut store,
            &empty,
            &mut focus,
            StudioKeyPress {
                key: StudioKey::Digit(2),
                mods: StudioModifiers::ALT,
            },
        ));
        assert_eq!(
            store.shell().route,
            StudioRoute::default_for(NavDestination::Avatar)
        );
        drop(handle_studio_key(
            &mut store,
            &empty,
            &mut focus,
            StudioKeyPress {
                key: StudioKey::KeyB,
                mods: StudioModifiers::CTRL,
            },
        ));
        assert!(store.shell().inspector_collapsed);
        drop(handle_studio_key(
            &mut store,
            &empty,
            &mut focus,
            StudioKeyPress {
                key: StudioKey::Function(2),
                mods: StudioModifiers::NONE,
            },
        ));
        assert!(store.staged().camera.transition_target.is_some());
    }
}
