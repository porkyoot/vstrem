//! TDD RED -> GREEN + `proptest` verification of `AvatarBounds` camera & gaze auto-framing.

use glam::{Mat4, Vec3, Vec4};
use proptest::prelude::*;
use vstrem_core::reduce;
use vstrem_domain::{
    AppEvent, AppState, AspectRatioPreset, AvatarAssetPath, AvatarBounds, CameraPreset,
    CameraPresetSlot, VrmMetadata, VrmVersion,
};

fn project_ndc(preset: CameraPreset, aspect: f32, world: Vec3) -> Vec3 {
    let dist = preset.distance;
    let eye = preset.target
        + Vec3::new(
            dist * preset.pitch_rad.cos() * preset.yaw_rad.sin(),
            dist * preset.pitch_rad.sin(),
            dist * preset.pitch_rad.cos() * preset.yaw_rad.cos(),
        );
    let f = (preset.target - eye).normalize();
    let s = f.cross(Vec3::Y).normalize();
    let u = s.cross(f);
    let view = Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    );
    let fl = 1.0 / (preset.fov.get().to_radians() * 0.5).tan();
    let z_near = 0.05_f32;
    let z_far = 50.0_f32;
    let r = z_far / (z_near - z_far);
    let proj = Mat4::from_cols(
        Vec4::new(fl / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, fl, 0.0, 0.0),
        Vec4::new(0.0, 0.0, r, -1.0),
        Vec4::new(0.0, 0.0, r * z_near, 0.0),
    );
    let clip = proj * view * world.extend(1.0);
    clip.truncate() / clip.w
}

#[test]
fn avatar_loaded_auto_adapts_camera_presets_and_gaze_to_chibi_and_tall_avatars()
-> Result<(), Box<dyn std::error::Error>> {
    let path = AvatarAssetPath::new("avatars/Etoile5_VTuber.vrm")?;
    let mut chibi_meta = VrmMetadata::new("Chibi", VrmVersion::Vrm10);
    chibi_meta.bounds = AvatarBounds::sanitized(
        Vec3::new(-0.22, 0.0, -0.14),
        Vec3::new(0.22, 0.80, 0.16),
        0.62,
        0.38,
    );
    let mut tall_meta = VrmMetadata::new("Tall", VrmVersion::Vrm10);
    tall_meta.bounds = AvatarBounds::sanitized(
        Vec3::new(-0.55, 0.0, -0.25),
        Vec3::new(0.55, 2.40, 0.28),
        2.08,
        1.25,
    );

    let (chibi_state, _) = reduce(
        &AppState::default(),
        AppEvent::AvatarLoaded {
            path: path.clone(),
            metadata: chibi_meta,
        },
    );
    let (tall_state, _) = reduce(
        &AppState::default(),
        AppEvent::AvatarLoaded {
            path,
            metadata: tall_meta,
        },
    );

    assert!(chibi_state.camera.distance < tall_state.camera.distance);
    assert!(chibi_state.camera.target.y < tall_state.camera.target.y);
    assert!(
        (chibi_state.tracking_tuning.gaze_target.y - 0.62).abs() < 0.08,
        "chibi gaze target should align with chibi head_y"
    );
    assert!(
        (tall_state.tracking_tuning.gaze_target.y - 2.08).abs() < 0.12,
        "tall gaze target should align with tall head_y"
    );

    let chibi_close = chibi_state.camera.presets[CameraPresetSlot::Slot2.index()]
        .ok_or("missing chibi close-up preset")?;
    let tall_close = tall_state.camera.presets[CameraPresetSlot::Slot2.index()]
        .ok_or("missing tall close-up preset")?;
    assert!(chibi_close.target.y < 0.75 && tall_close.target.y > 1.95);
    Ok(())
}

proptest! {
    #[test]
    fn full_body_preset_always_fits_entire_avatar_aabb_without_clipping(
        height in 0.55_f32..3.2_f32,
        width in 0.25_f32..1.5_f32,
        depth in 0.15_f32..0.7_f32,
        cx in -0.4_f32..0.4_f32,
        foot_y in -0.2_f32..0.3_f32,
        aspect_idx in 0_usize..5,
    ) {
        let min = Vec3::new(width.mul_add(-0.5, cx), foot_y, -depth * 0.5);
        let max = Vec3::new(width.mul_add(0.5, cx), foot_y + height, depth * 0.5);
        let head_y = height.mul_add(0.84, foot_y);
        let hips_y = height.mul_add(0.52, foot_y);
        let Some(bounds) = AvatarBounds::sanitized(min, max, head_y, hips_y) else {
            return Ok(());
        };
        let aspect_preset = [
            AspectRatioPreset::Ultrawide21x9,
            AspectRatioPreset::Widescreen16x9,
            AspectRatioPreset::Classic4x3,
            AspectRatioPreset::Square1x1,
            AspectRatioPreset::Vertical9x16,
        ][aspect_idx];
        let mut state = AppState::default();
        state.camera.aspect_ratio = aspect_preset;
        vstrem_core::camera_framing::adapt_to_avatar_bounds(&mut state.camera, bounds, true);

        let Some(full) = state.camera.presets[CameraPresetSlot::Slot3.index()] else {
            prop_assert!(false, "missing Slot3 Full Body preset");
            return Ok(());
        };
        let aspect = aspect_preset.ratio();
        for corner in [
            Vec3::new(min.x, min.y, max.z),
            Vec3::new(max.x, min.y, max.z),
            Vec3::new(min.x, max.y, max.z),
            Vec3::new(max.x, max.y, max.z),
        ] {
            let ndc = project_ndc(full, aspect, corner);
            prop_assert!(
                ndc.x.abs() <= 0.96 && ndc.y.abs() <= 0.96,
                "avatar corner {corner:?} clipped in Full Body ({aspect_preset:?}): ndc={ndc:?}, preset={full:?}"
            );
        }
    }
}
