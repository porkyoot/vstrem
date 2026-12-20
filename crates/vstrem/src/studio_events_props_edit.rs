//! Staged 3D prop selection, anchor slot assignment, and offset/scale scroll handlers (`screen-12`).

use vstrem_core::BroadcastStore;
use vstrem_domain::{AppEvent, AppState, AttachedProp, PropSlot};
use vstrem_i18n::PropsFxI18nKey;

use crate::actor_ops::build_auto_toggle_prop;
use crate::studio_events_types::{PageAction, apply_store_edit};

pub fn ensure_selected_prop_mut(st: &mut AppState) -> &mut AttachedProp {
    let id = if st.props.selected_prop_id.is_empty() {
        "glasses".to_owned()
    } else {
        st.props.selected_prop_id.clone()
    };
    st.props.selected_prop_id.clone_from(&id);
    st.props.props.entry(id.clone()).or_insert(AttachedProp {
        id,
        slot: PropSlot::RightHand,
        local_offset: glam::Vec3::ZERO,
        local_rotation: glam::Quat::IDENTITY,
        scale: 1.0,
        visible: true,
    })
}

pub fn toggle_staged_prop(
    store: &mut BroadcastStore<AppState>,
    id: &str,
    slot: PropSlot,
) -> PageAction {
    drop(apply_store_edit(store, |st| {
        id.clone_into(&mut st.props.selected_prop_id);
    }));
    let staged = store.staged();
    if staged.props.props.contains_key(id) {
        return PageAction::Event(build_auto_toggle_prop(staged, id.to_owned()));
    }
    PageAction::Event(AppEvent::UpsertProp(AttachedProp {
        id: id.to_owned(),
        slot,
        local_offset: glam::Vec3::ZERO,
        local_rotation: glam::Quat::IDENTITY,
        scale: 1.0,
        visible: true,
    }))
}

pub fn set_selected_prop_anchor(
    store: &mut BroadcastStore<AppState>,
    slot: PropSlot,
) -> PageAction {
    let mut updated = apply_store_edit(store, |st| {
        ensure_selected_prop_mut(st).slot = slot;
    });
    let props = &store.staged().props;
    if let Some(prop) = props.active_prop().cloned() {
        updated = PageAction::Event(AppEvent::UpsertProp(prop));
    }
    updated
}

/// Routes scroll-wheel adjustments on `screen-12` (`PropsOffsetX`, `PropsUniformScale`).
pub fn route_props_fx_scroll(
    store: &mut BroadcastStore<AppState>,
    p: PropsFxI18nKey,
    delta: f32,
) -> PageAction {
    match p {
        PropsFxI18nKey::PropsOffsetX => apply_store_edit(store, |st| {
            let prop = ensure_selected_prop_mut(st);
            prop.local_offset.x = (prop.local_offset.x + delta).clamp(-2.0, 2.0);
        }),
        PropsFxI18nKey::PropsUniformScale => apply_store_edit(store, |st| {
            let prop = ensure_selected_prop_mut(st);
            prop.scale = delta.mul_add(2.5, prop.scale).clamp(0.25, 2.75);
        }),
        _ => PageAction::Unhandled,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppState, PropSlot};
    use vstrem_i18n::PropsFxI18nKey;

    use super::{route_props_fx_scroll, set_selected_prop_anchor};

    #[test]
    fn updates_selected_prop_anchor_and_scrolls_offset_and_scale() {
        let mut store = BroadcastStore::new(AppState::default());
        drop(set_selected_prop_anchor(&mut store, PropSlot::Head));
        drop(route_props_fx_scroll(
            &mut store,
            PropsFxI18nKey::PropsOffsetX,
            0.25,
        ));
        drop(route_props_fx_scroll(
            &mut store,
            PropsFxI18nKey::PropsUniformScale,
            0.10,
        ));
        let prop = store.live().props.active_prop();
        assert!(
            prop.is_some_and(|p| p.slot == PropSlot::Head
                && p.local_offset.x > 0.2
                && p.scale > 1.2)
        );
    }
}
