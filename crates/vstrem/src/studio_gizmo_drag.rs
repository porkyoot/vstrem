//! Interactive 3D gizmo mouse raycast picking and drag controller (`screen-04`, `07`, `12`).

use glam::{Vec2, Vec3};
use vstrem_adapters::{
    BONE_GIZMO_RADIUS_M, PROP_GIZMO_AXIS_LEN_M, avatar_gizmo_scale, compute_camera_matrices,
};
use vstrem_core::BroadcastStore;
use vstrem_core::gizmo::{
    GizmoHandle, MoveScaleSpec, Ray3, ScreenViewport, pick_move_scale_gizmo, pick_rotation_ring,
    ray_sphere_distance,
};
use vstrem_core::gizmo_drag::{DragRays, compute_axis_drag_delta};
use vstrem_domain::{AppEffect, AppState, AvatarSubView, FaceSubView, PropsFxSubView, StudioRoute};
use vstrem_ui_layout::SolvedLayout;

use crate::studio_gizmo_apply::{
    apply_bone_ring_drag, apply_gaze_drag, apply_prop_scale, apply_prop_translate,
};
use crate::studio_input_types::InputStepCtx;

const RING_PICK_TOL_M: f32 = 0.065;
const PROP_HIT_RADIUS_M: f32 = 0.065;
const GAZE_PICK_RADIUS_M: f32 = 0.11;

/// Computes the exact 3D crop [`ScreenViewport`] matching `StageViewportSlot` (`WidgetId(5011)`).
#[must_use]
pub fn stage_crop_viewport(solved: &SolvedLayout, aspect: f32) -> Option<ScreenViewport> {
    let c = solved.controls.iter().find(|c| c.id.0 == 5011)?;
    let safe_aspect = if aspect.is_finite() && aspect > 0.1 {
        aspect
    } else {
        16.0 / 9.0
    };
    let max_w = (c.width - 32.0).max(60.0);
    let max_h = (c.height - 48.0).max(60.0);
    let (w, h) = if max_w / max_h > safe_aspect {
        (max_h * safe_aspect, max_h)
    } else {
        (max_w, max_w / safe_aspect)
    };
    let min_x = (c.width - w).mul_add(0.5, c.x);
    let min_y = (c.height - h).mul_add(0.5, c.y);
    Some(ScreenViewport {
        min: Vec2::new(min_x, min_y),
        size: Vec2::new(w, h),
    })
}

/// Active 3D gizmo drag session state.
#[derive(Default)]
pub struct GizmoDragState {
    active: Option<ActiveGizmoDrag>,
}

#[derive(Debug, Clone, Copy)]
struct ActiveGizmoDrag {
    handle: GizmoHandle,
    center: Vec3,
    last_ray: Ray3,
    last_screen: Vec2,
}

impl GizmoDragState {
    /// Returns `true` when a 3D gizmo handle drag is currently active.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// Ends any active 3D gizmo drag, returning `true` if one was active.
    pub const fn end(&mut self) -> bool {
        self.active.take().is_some()
    }

    /// Attempts to pick an interactive 3D gizmo handle at `pos` on the active route.
    pub fn try_begin(&mut self, ctx: &InputStepCtx<'_>, pos: Vec2) -> bool {
        let Some(center) = ctx.gizmo_origin else {
            return false;
        };
        let Some(ray) = screen_ray_for_staged(ctx.store.staged(), ctx.solved, pos) else {
            return false;
        };
        let scale = avatar_gizmo_scale(ctx.store.staged());
        let handle = match ctx.store.shell().route {
            StudioRoute::Avatar(AvatarSubView::BoneOffsets) => pick_rotation_ring(
                ray,
                center,
                BONE_GIZMO_RADIUS_M * scale,
                RING_PICK_TOL_M * scale,
            )
            .map(GizmoHandle::RotateRing),
            StudioRoute::Face(FaceSubView::EyesBlink) => {
                ray_sphere_distance(ray, center, GAZE_PICK_RADIUS_M * scale)
                    .map(|_| GizmoHandle::GazeReticle)
            }
            StudioRoute::PropsFx(PropsFxSubView::PropsAnchors) => pick_move_scale_gizmo(
                ray,
                MoveScaleSpec {
                    center,
                    axis_len: PROP_GIZMO_AXIS_LEN_M * scale,
                    hit_radius: PROP_HIT_RADIUS_M * scale,
                },
            ),
            _ => None,
        };
        let Some(handle) = handle else {
            return false;
        };
        self.active = Some(ActiveGizmoDrag {
            handle,
            center,
            last_ray: ray,
            last_screen: pos,
        });
        true
    }

    /// Advances an active 3D gizmo drag and mutates `store.staged()`.
    pub fn step_drag(
        &mut self,
        store: &mut BroadcastStore<AppState>,
        solved: &SolvedLayout,
        pos: Vec2,
    ) -> Vec<AppEffect> {
        let Some(drag) = &mut self.active else {
            return Vec::new();
        };
        let Some(curr_ray) = screen_ray_for_staged(store.staged(), solved, pos) else {
            return Vec::new();
        };
        let rays = DragRays {
            prev: drag.last_ray,
            curr: curr_ray,
        };
        let dx_px = pos.x - drag.last_screen.x;
        drag.last_ray = curr_ray;
        drag.last_screen = pos;
        match drag.handle {
            GizmoHandle::RotateRing(axis) => apply_bone_ring_drag(store, rays, drag.center, axis),
            GizmoHandle::GazeReticle => apply_gaze_drag(store, curr_ray, drag.center.z),
            GizmoHandle::TranslateAxis(axis) => {
                let d = compute_axis_drag_delta(rays, drag.center, axis);
                drag.center += axis.unit_vec() * d;
                apply_prop_translate(store, axis.unit_vec() * d)
            }
            GizmoHandle::UniformScale => apply_prop_scale(store, dx_px * 0.008),
        }
    }
}

fn screen_ray_for_staged(staged: &AppState, solved: &SolvedLayout, pos: Vec2) -> Option<Ray3> {
    let aspect = staged.camera.aspect_ratio.ratio();
    let vp = stage_crop_viewport(solved, aspect)?;
    let (view_proj, _) = compute_camera_matrices(&staged.camera, aspect);
    Ray3::from_screen(pos, vp, view_proj.inverse())
}

#[cfg(test)]
mod tests {
    use vstrem_ui_layout::{ControlBounds, SolvedLayout, WidgetId, ZLayer};

    use super::stage_crop_viewport;

    #[test]
    fn stage_crop_viewport_matches_aspect_ratio_inside_slot() {
        let solved = SolvedLayout {
            root_size: (1600.0, 1000.0),
            controls: vec![ControlBounds {
                id: WidgetId(5011),
                label: vstrem_i18n::I18nKey::NavLive,
                x: 400.0,
                y: 0.0,
                width: 1200.0,
                height: 1000.0,
                min_hit_height: 56.0,
                z_layer: ZLayer::default(),
            }],
            surfaces: Vec::new(),
            anatomy: std::collections::BTreeMap::new(),
        };
        let vp = stage_crop_viewport(&solved, 16.0 / 9.0);
        assert!(vp.is_some_and(|v| ((v.size.x / v.size.y) - (16.0 / 9.0)).abs() < 1e-3));
    }
}
