//! Pure bone-attached 3D props state transitions with slot-conflict resolution.

use vstrem_domain::{AttachedProp, AttachedPropState, PropSlot};

fn hide_slot_conflicts(props: &mut AttachedPropState, slot: PropSlot, keep_id: &str) {
    for (id, prop) in &mut props.props {
        if prop.slot == slot && id != keep_id {
            prop.visible = false;
        }
    }
}

/// Inserts or updates a bone-attached prop, resolving same-slot visibility conflicts.
pub fn upsert_prop(props: &mut AttachedPropState, prop: AttachedProp) {
    if prop.visible {
        hide_slot_conflicts(props, prop.slot, &prop.id);
    }
    props.props.insert(prop.id.clone(), prop);
}

/// Toggles visibility of an existing attached prop by ID, resolving same-slot conflicts.
pub fn toggle_prop(props: &mut AttachedPropState, id: &str, visible: bool) {
    let Some(slot) = props.props.get(id).map(|p| p.slot) else {
        return;
    };
    if visible {
        hide_slot_conflicts(props, slot, id);
    }
    if let Some(prop) = props.props.get_mut(id) {
        prop.visible = visible;
    }
}

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};
    use vstrem_domain::{AttachedProp, AttachedPropState, PropSlot};

    use super::{toggle_prop, upsert_prop};

    #[test]
    fn toggling_or_upserting_visible_prop_resolves_same_slot_conflicts() {
        let mut props = AttachedPropState::default();
        upsert_prop(
            &mut props,
            AttachedProp {
                id: "hat".to_owned(),
                slot: PropSlot::Head,
                local_offset: Vec3::ZERO,
                local_rotation: Quat::IDENTITY,
                scale: 1.0,
                visible: true,
            },
        );
        upsert_prop(
            &mut props,
            AttachedProp {
                id: "mug".to_owned(),
                slot: PropSlot::Desk,
                local_offset: Vec3::ZERO,
                local_rotation: Quat::IDENTITY,
                scale: 1.0,
                visible: true,
            },
        );
        upsert_prop(
            &mut props,
            AttachedProp {
                id: "ears".to_owned(),
                slot: PropSlot::Head,
                local_offset: Vec3::Y,
                local_rotation: Quat::IDENTITY,
                scale: 1.0,
                visible: true,
            },
        );

        assert!(!props.props.get("hat").is_some_and(|p| p.visible));
        assert!(props.props.get("ears").is_some_and(|p| p.visible));
        assert!(props.props.get("mug").is_some_and(|p| p.visible));

        toggle_prop(&mut props, "hat", true);
        assert!(props.props.get("hat").is_some_and(|p| p.visible));
        assert!(!props.props.get("ears").is_some_and(|p| p.visible));
        assert!(props.props.get("mug").is_some_and(|p| p.visible));

        toggle_prop(&mut props, "missing", true);
        assert_eq!(props.props.len(), 3);
    }
}
