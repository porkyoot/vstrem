//! Pure perspective-exact camera preset adaptation to any loaded [`AvatarBounds`].

use glam::Vec3;
use vstrem_domain::{
    AspectRatioPreset, AvatarBounds, CameraPreset, CameraPresetSlot, FovDegrees, StageCameraState,
};

const MIN_DISTANCE_M: f32 = 0.4;
const MAX_DISTANCE_M: f32 = 8.0;

#[derive(Clone, Copy)]
struct FramingOptics {
    fov: FovDegrees,
    aspect: AspectRatioPreset,
    front_depth: f32,
}

fn fit_perspective_distance(optics: FramingOptics, span_y: f32, span_x: f32) -> f32 {
    let half_tan = (optics.fov.get().to_radians() * 0.5).tan().max(0.05);
    let aspect = optics.aspect.ratio().max(0.2);
    let dist_y = (0.5 * span_y.max(0.10)) / half_tan;
    let dist_x = (0.5 * span_x.max(0.10)) / (aspect * half_tan);
    let raw = dist_y
        .max(dist_x)
        .mul_add(1.16, optics.front_depth.max(0.04));
    raw.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M)
}

fn build_close_and_bust(
    bounds: AvatarBounds,
    optics: FramingOptics,
) -> (CameraPreset, CameraPreset) {
    let center = bounds.center();
    let h = bounds.height();
    let w = bounds.width();
    let top_y = bounds.top_y();
    let foot_y = bounds.foot_y();
    let bust_floor = h
        .mul_add(0.10, bounds.hips_y)
        .min(h.mul_add(-0.38, top_y))
        .max(foot_y);
    let bust = CameraPreset {
        yaw_rad: 0.0,
        pitch_rad: 0.0,
        distance: fit_perspective_distance(optics, (top_y - bust_floor).max(0.25 * h), w * 0.68),
        target: Vec3::new(center.x, f32::midpoint(bust_floor, top_y), center.z),
        fov: optics.fov,
    };
    let crown = (top_y - bounds.head_y).max(0.11 * h);
    let close_span = (crown * 2.25).clamp(0.22 * h, 0.56 * h);
    let close_y = close_span.mul_add(-0.48, top_y).clamp(bounds.hips_y, top_y);
    let close_up = CameraPreset {
        yaw_rad: 0.0,
        pitch_rad: 0.0,
        distance: fit_perspective_distance(optics, close_span, w * 0.48),
        target: Vec3::new(center.x, close_y, center.z),
        fov: optics.fov,
    };
    (bust, close_up)
}

fn compute_adapted_presets(
    bounds: AvatarBounds,
    fov: FovDegrees,
    aspect: AspectRatioPreset,
) -> [CameraPreset; 4] {
    let center = bounds.center();
    let h = bounds.height();
    let w = bounds.width();
    let top_y = bounds.top_y();
    let foot_y = bounds.foot_y();
    let optics = FramingOptics {
        fov,
        aspect,
        front_depth: (bounds.max.z - center.z).max(0.06),
    };
    let (bust, close_up) = build_close_and_bust(bounds, optics);
    let full_body = CameraPreset {
        yaw_rad: 0.0,
        pitch_rad: 0.0,
        distance: fit_perspective_distance(optics, h, w),
        target: Vec3::new(center.x, f32::midpoint(foot_y, top_y), center.z),
        fov,
    };
    let desk_floor = bounds.hips_y.min(h.mul_add(-0.48, top_y)).max(foot_y);
    let desk = CameraPreset {
        yaw_rad: 0.18,
        pitch_rad: 0.08,
        distance: fit_perspective_distance(optics, (top_y - desk_floor).max(0.32 * h), w * 0.78),
        target: Vec3::new(center.x, f32::midpoint(desk_floor, top_y), center.z),
        fov,
    };
    [bust, close_up, full_body, desk]
}

/// Updates `cam.aspect_ratio` and recomputes adapted presets `1..=4` when `bounds` is available.
pub fn set_aspect_ratio_with_bounds(
    cam: &mut StageCameraState,
    ratio: AspectRatioPreset,
    bounds: Option<AvatarBounds>,
) {
    super::camera::set_aspect_ratio(cam, ratio);
    if let Some(ab) = bounds {
        for (idx, preset) in compute_adapted_presets(ab, cam.fov, ratio)
            .into_iter()
            .enumerate()
        {
            cam.presets[idx] = Some(preset);
        }
    }
}

/// Adapts `cam.presets[0..4]` (`Bust`, `Close-Up`, `Full Body`, `Desk`) to `bounds` and frames
/// the active (or default `Slot1` `Bust`) preset.
pub fn adapt_to_avatar_bounds(
    cam: &mut StageCameraState,
    bounds: AvatarBounds,
    reduced_motion: bool,
) {
    for (slot_idx, preset) in compute_adapted_presets(bounds, cam.fov, cam.aspect_ratio)
        .into_iter()
        .enumerate()
    {
        cam.presets[slot_idx] = Some(preset);
    }
    let active_slot = cam.active_preset.unwrap_or(CameraPresetSlot::Slot1);
    super::camera::select_preset(cam, active_slot, reduced_motion);
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use vstrem_domain::{AvatarBounds, CameraPresetSlot, StageCameraState};

    use super::adapt_to_avatar_bounds;

    #[test]
    fn adapts_four_canonical_presets_monotonically_by_framing_span() {
        let Some(bounds) = AvatarBounds::sanitized(
            Vec3::new(-0.32, 0.0, -0.18),
            Vec3::new(0.32, 1.58, 0.18),
            1.36,
            0.84,
        ) else {
            return;
        };
        let mut cam = StageCameraState::default();
        adapt_to_avatar_bounds(&mut cam, bounds, true);
        let close = cam.presets[CameraPresetSlot::Slot2.index()];
        let bust = cam.presets[CameraPresetSlot::Slot1.index()];
        let full = cam.presets[CameraPresetSlot::Slot3.index()];
        assert!(
            close.is_some_and(|c| bust.is_some_and(|b| full.is_some_and(|f| {
                c.distance < b.distance && b.distance < f.distance && c.target.y > f.target.y
            })))
        );
    }
}
