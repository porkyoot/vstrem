//! Avatar screens (`screen-02`..`05`) click, bone-offset, turntable, and `SpringBone` handlers.

use vstrem_core::BroadcastStore;
use vstrem_domain::{
    AppEvent, AppState, BoneGizmoMode, HumanoidBone, OscChannel, SpringBoneGroup,
    SymmetricBoneOffset, TurntableState, UnitFloat,
};
use vstrem_i18n::PageI18nKey;

use crate::studio_events_types::{PageAction, apply_store_edit};

const EDITABLE_BONES: [HumanoidBone; 5] = [
    HumanoidBone::LeftUpperArm,
    HumanoidBone::LeftLowerArm,
    HumanoidBone::Head,
    HumanoidBone::Spine,
    HumanoidBone::LeftHand,
];

const GROUP_NAMES: [&str; 3] = ["Hair", "Ears", "Cape"];

fn next_editable_bone(current: HumanoidBone) -> HumanoidBone {
    let idx = EDITABLE_BONES
        .iter()
        .position(|&b| b == current)
        .unwrap_or(0);
    EDITABLE_BONES[(idx + 1) % EDITABLE_BONES.len()]
}

/// Returns the active selected bone offset (or zero default with current mirror symmetry).
pub fn current_bone_offset(store: &BroadcastStore<AppState>) -> SymmetricBoneOffset {
    let tuning = store.staged().tracking_tuning;
    let bone = tuning.selected_bone;
    store
        .staged()
        .bone_offsets
        .get(&bone)
        .copied()
        .unwrap_or(SymmetricBoneOffset {
            bone,
            euler_offset_rad: glam::Vec3::ZERO,
            mirror_symmetry: tuning.bone_mirror_symmetry,
        })
}

fn seed_spring_groups(st: &mut AppState) {
    while st.spring_groups.len() < GROUP_NAMES.len() {
        let name = GROUP_NAMES[st.spring_groups.len()];
        st.spring_groups.push(SpringBoneGroup {
            name: name.to_owned(),
            stiffness: st.wind.spring_stiffness_scale,
            damping: st.wind.spring_damping,
            gravity: st.wind.gravity_scale,
            affected_by_wind: true,
        });
    }
}

/// Ensures all 3 canonical `SpringBoneGroup` entries (`Hair`, `Ears`, `Cape`) exist and returns the selected one.
pub fn ensure_selected_spring_group_mut(st: &mut AppState) -> &mut SpringBoneGroup {
    seed_spring_groups(st);
    let idx = st.tracking_tuning.selected_spring_group.min(2);
    &mut st.spring_groups[idx]
}

/// Routes `screen-03` OSC channel toggles and `screen-04` bone selector/gizmo/reset/mirror clicks.
pub fn route_osc_and_bone_click(
    store: &mut BroadcastStore<AppState>,
    p: PageI18nKey,
) -> PageAction {
    let tuning = store.staged().tracking_tuning;
    let mask = tuning.osc_channels;
    match p {
        PageI18nKey::OscChannelBody => {
            PageAction::Event(AppEvent::SetOscChannelMask(mask.toggle(OscChannel::Body)))
        }
        PageI18nKey::OscChannelHands => {
            PageAction::Event(AppEvent::SetOscChannelMask(mask.toggle(OscChannel::Hands)))
        }
        PageI18nKey::OscChannelFace => {
            PageAction::Event(AppEvent::SetOscChannelMask(mask.toggle(OscChannel::Face)))
        }
        PageI18nKey::BoneGizmoModeRotate => apply_store_edit(store, |st| {
            st.tracking_tuning.bone_gizmo_mode = BoneGizmoMode::Rotate;
        }),
        PageI18nKey::BoneGizmoModeTranslate => apply_store_edit(store, |st| {
            st.tracking_tuning.bone_gizmo_mode = BoneGizmoMode::Translate;
        }),
        PageI18nKey::BoneSelectorTitle => PageAction::Event(AppEvent::SelectBoneOffset(
            next_editable_bone(tuning.selected_bone),
        )),
        PageI18nKey::BoneResetSelected => {
            PageAction::Event(AppEvent::ResetBoneOffset(tuning.selected_bone))
        }
        PageI18nKey::BoneResetAll => PageAction::Event(AppEvent::ResetAllBoneOffsets),
        PageI18nKey::BoneMirrorSymmetry => {
            let prev = current_bone_offset(store);
            PageAction::Event(AppEvent::SetBoneOffset(SymmetricBoneOffset {
                mirror_symmetry: !prev.mirror_symmetry,
                ..prev
            }))
        }
        _ => PageAction::Unhandled,
    }
}

/// Routes `screen-02` library/turntable and `screen-05` `SpringBone` clicks.
pub fn route_turntable_and_spring_click(
    store: &mut BroadcastStore<AppState>,
    p: PageI18nKey,
) -> PageAction {
    let lib_action = route_library_or_turntable_click(store, p);
    if !matches!(lib_action, PageAction::Unhandled) {
        return lib_action;
    }
    route_spring_group_click(store, p)
}

fn route_library_or_turntable_click(
    store: &mut BroadcastStore<AppState>,
    p: PageI18nKey,
) -> PageAction {
    match p {
        PageI18nKey::AvatarImportVrm => {
            let lib = &store.staged().avatar_library;
            PageAction::Event(AppEvent::LoadAvatarRequested(lib.import_candidate.clone()))
        }
        PageI18nKey::AvatarFilterVrm10 => {
            apply_store_edit(store, |st| st.avatar_library.toggle_vrm10())
        }
        PageI18nKey::AvatarFilterVrm0x => {
            apply_store_edit(store, |st| st.avatar_library.toggle_vrm0x())
        }
        PageI18nKey::AvatarTurntablePlayPause => {
            set_turntable(store, store.shell().turntable.toggle_play())
        }
        PageI18nKey::AvatarTurntableSpeed05x => set_turntable(store, TurntableState::Playing05x),
        PageI18nKey::AvatarTurntableSpeed10x => set_turntable(store, TurntableState::Playing10x),
        _ => PageAction::Unhandled,
    }
}

fn route_spring_group_click(store: &mut BroadcastStore<AppState>, p: PageI18nKey) -> PageAction {
    match p {
        PageI18nKey::SpringAddGroup => {
            let next_idx = (store.staged().tracking_tuning.selected_spring_group + 1) % 3;
            select_spring_group(store, next_idx)
        }
        PageI18nKey::SpringGroupHair => select_spring_group(store, 0),
        PageI18nKey::SpringGroupEars => select_spring_group(store, 1),
        PageI18nKey::SpringGroupCape => select_spring_group(store, 2),
        PageI18nKey::SpringAffectedByWind => apply_store_edit(store, |st| {
            let g = ensure_selected_spring_group_mut(st);
            g.affected_by_wind = !g.affected_by_wind;
        }),
        PageI18nKey::SpringTriggerTestGust => apply_store_edit(store, |st| {
            st.wind.enabled = true;
            st.wind.speed = UnitFloat::clamped(0.85);
            st.wind.gust_strength = UnitFloat::clamped(0.95);
            st.wind.gust_phase_rad = std::f32::consts::FRAC_PI_2;
        }),
        _ => PageAction::Unhandled,
    }
}

fn set_turntable(store: &mut BroadcastStore<AppState>, next: TurntableState) -> PageAction {
    store.update_shell(|s| s.turntable = next);
    PageAction::Applied
}

fn select_spring_group(store: &mut BroadcastStore<AppState>, idx: usize) -> PageAction {
    apply_store_edit(store, |st| {
        st.tracking_tuning.selected_spring_group = idx.min(2);
        seed_spring_groups(st);
    })
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppEvent, AppState, HumanoidBone, TurntableState};
    use vstrem_i18n::PageI18nKey;

    use super::{PageAction, route_osc_and_bone_click, route_turntable_and_spring_click};

    #[test]
    fn routes_bone_cycle_turntable_and_spring_groups() {
        let mut store = BroadcastStore::new(AppState::default());
        assert!(matches!(
            route_osc_and_bone_click(&mut store, PageI18nKey::BoneSelectorTitle),
            PageAction::Event(AppEvent::SelectBoneOffset(HumanoidBone::LeftLowerArm))
        ));
        drop(route_turntable_and_spring_click(
            &mut store,
            PageI18nKey::AvatarTurntableSpeed05x,
        ));
        assert_eq!(store.shell().turntable, TurntableState::Playing05x);
        drop(route_turntable_and_spring_click(
            &mut store,
            PageI18nKey::SpringGroupCape,
        ));
        assert_eq!(store.live().tracking_tuning.selected_spring_group, 2);
        assert_eq!(store.live().spring_groups.len(), 3);
    }
}
