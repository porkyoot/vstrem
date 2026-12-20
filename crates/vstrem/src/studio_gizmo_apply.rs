//! Pure `BroadcastStore` mutation helpers for 3D gizmo drags (`screen-04`, `07`, `12`).

use glam::{Quat, Vec3};
use vstrem_core::gizmo::{GizmoAxis, Ray3};
use vstrem_core::gizmo_drag::{DragRays, compute_gaze_reticle_position, compute_ring_drag_delta};
use vstrem_core::{BroadcastStore, dispatch_event};
use vstrem_domain::{
    AppEffect, AppEvent, AppState, AttachedProp, PropSlot, SignedUnitFloat, SymmetricBoneOffset,
};

pub fn apply_bone_ring_drag(
    store: &mut BroadcastStore<AppState>,
    rays: DragRays,
    center: Vec3,
    axis: GizmoAxis,
) -> Vec<AppEffect> {
    let delta = compute_ring_drag_delta(rays, center, axis);
    if !delta.is_finite() || delta.abs() < 1e-5 {
        return Vec::new();
    }
    let staged = store.staged();
    let bone = staged.tracking_tuning.selected_bone;
    let mirror = staged.tracking_tuning.bone_mirror_symmetry;
    let mut euler = staged
        .bone_offsets
        .get(&bone)
        .map_or(Vec3::ZERO, |o| o.euler_offset_rad);
    let lim = std::f32::consts::FRAC_PI_2;
    match axis {
        GizmoAxis::X => euler.x = (euler.x + delta).clamp(-lim, lim),
        GizmoAxis::Y => euler.y = (euler.y + delta).clamp(-lim, lim),
        GizmoAxis::Z => euler.z = (euler.z + delta).clamp(-lim, lim),
    }
    dispatch_event(
        store,
        AppEvent::SetBoneOffset(SymmetricBoneOffset {
            bone,
            euler_offset_rad: euler,
            mirror_symmetry: mirror,
        }),
    )
    .into_iter()
    .collect()
}

pub fn apply_gaze_drag(
    store: &mut BroadcastStore<AppState>,
    ray: Ray3,
    plane_z: f32,
) -> Vec<AppEffect> {
    let Some(target) = compute_gaze_reticle_position(ray, plane_z) else {
        return Vec::new();
    };
    let gx = (target.x / 0.8).clamp(-1.0, 1.0);
    let gy = ((target.y - 1.45) / 0.55).clamp(-1.0, 1.0);
    let eye_rot = Quat::from_euler(glam::EulerRot::YXZ, gx * 0.35, -gy * 0.28, 0.0);
    drop(store.apply_edit(|st| {
        st.tracking_tuning.gaze_target = target;
        st.facial.eye_left_x = SignedUnitFloat::clamped(gx);
        st.facial.eye_right_x = SignedUnitFloat::clamped(gx);
        st.facial.eye_left_y = SignedUnitFloat::clamped(gy);
        st.facial.eye_right_y = SignedUnitFloat::clamped(gy);
        st.motion.left_eye_rotation = eye_rot;
        st.motion.right_eye_rotation = eye_rot;
    }));
    Vec::new()
}

pub fn apply_prop_translate(store: &mut BroadcastStore<AppState>, delta: Vec3) -> Vec<AppEffect> {
    if delta.is_finite() && delta.length_squared() >= 1e-8 {
        drop(store.apply_edit(|st| {
            let prop = ensure_active_prop(st);
            prop.local_offset =
                (prop.local_offset + delta).clamp(Vec3::splat(-2.0), Vec3::splat(2.0));
        }));
    }
    Vec::new()
}

pub fn apply_prop_scale(store: &mut BroadcastStore<AppState>, delta: f32) -> Vec<AppEffect> {
    if delta.is_finite() && delta.abs() >= 1e-5 {
        drop(store.apply_edit(|st| {
            let prop = ensure_active_prop(st);
            prop.scale = (prop.scale + delta).clamp(0.2, 3.5);
        }));
    }
    Vec::new()
}

fn ensure_active_prop(state: &mut AppState) -> &mut AttachedProp {
    let props = &mut state.props.props;
    let key = props
        .iter()
        .find(|(_, p)| p.visible)
        .or_else(|| props.iter().next())
        .map_or_else(|| "active_prop".to_owned(), |(k, _)| k.clone());
    props.entry(key.clone()).or_insert(AttachedProp {
        id: key,
        slot: PropSlot::RightHand,
        local_offset: Vec3::ZERO,
        local_rotation: Quat::IDENTITY,
        scale: 1.0,
        visible: true,
    })
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppState, PropsFxSubView, StudioRoute};

    use super::{apply_prop_scale, apply_prop_translate};

    #[test]
    fn prop_translate_and_scale_mutate_staged_prop() {
        let mut store = BroadcastStore::new(AppState::default());
        store.navigate(StudioRoute::PropsFx(PropsFxSubView::PropsAnchors));
        drop(apply_prop_translate(&mut store, Vec3::new(0.2, 0.0, 0.0)));
        drop(apply_prop_scale(&mut store, 0.5));
        let staged = store.staged();
        let prop = staged.props.props.values().next();
        assert!(
            prop.is_some_and(
                |p| (p.local_offset.x - 0.2).abs() < 1e-5 && (p.scale - 1.5).abs() < 1e-5
            )
        );
    }
}
