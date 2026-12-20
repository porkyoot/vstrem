//! E2E headless `wgpu` rendering and auto-framing verification on `avatars/Etoile5_VTuber.vrm`.

use std::path::{Path, PathBuf};

use vstrem_adapters::{RenderConfig, RenderedFrame, VrmRenderer, load_vrm_file};
use vstrem_core::reduce;
use vstrem_domain::{AppEvent, AppState, AspectRatioPreset, AvatarAssetPath, CameraPresetSlot};

#[derive(Debug, Clone, Copy)]
struct SilhouetteBbox {
    min_x: u32,
    max_x: u32,
    min_y: u32,
    max_y: u32,
    pixel_count: usize,
}

fn etoile5_vrm_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avatars/Etoile5_VTuber.vrm")
}

fn measure_silhouette(frame: &RenderedFrame) -> Option<SilhouetteBbox> {
    let mut bbox = SilhouetteBbox {
        min_x: frame.width,
        max_x: 0,
        min_y: frame.height,
        max_y: 0,
        pixel_count: 0,
    };
    for y in 0..frame.height {
        for x in 0..frame.width {
            let idx = usize::try_from((y * frame.width + x) * 4).unwrap_or(0);
            if frame.rgba.get(idx + 3).copied().unwrap_or(0) > 16 {
                bbox.min_x = bbox.min_x.min(x);
                bbox.max_x = bbox.max_x.max(x);
                bbox.min_y = bbox.min_y.min(y);
                bbox.max_y = bbox.max_y.max(y);
                bbox.pixel_count += 1;
            }
        }
    }
    (bbox.pixel_count > 0).then_some(bbox)
}

async fn init_etoile5_scene(
    width: u32,
    height: u32,
) -> Result<Option<(VrmRenderer, AppState)>, Box<dyn std::error::Error>> {
    let vrm_path = etoile5_vrm_path();
    if !vrm_path.exists() {
        return Ok(None);
    }
    let asset = load_vrm_file(&vrm_path)?;
    assert!(asset.metadata.bounds.is_some_and(|b| b.height() > 0.5));
    let Ok(mut renderer) = VrmRenderer::new_headless(RenderConfig { width, height }).await else {
        return Ok(None);
    };
    let mut state = AppState {
        reduced_motion: true,
        ..AppState::default()
    };
    (state, _) = reduce(
        &state,
        AppEvent::AvatarLoaded {
            path: AvatarAssetPath::new("avatars/Etoile5_VTuber.vrm")?,
            metadata: asset.metadata.clone(),
        },
    );
    renderer.load_avatar(asset);
    Ok(Some((renderer, state)))
}

#[tokio::test]
async fn renders_etoile5_vrm_centered_and_unclipped_across_16x9_presets()
-> Result<(), Box<dyn std::error::Error>> {
    let Some((mut renderer, base_state)) = init_etoile5_scene(640, 360).await? else {
        return Ok(());
    };
    let bust_box =
        measure_silhouette(&renderer.render_and_readback(&base_state, 0.016)?).ok_or("no bust")?;
    let bust_mid_x = f32::midpoint(
        f32::from(u16::try_from(bust_box.min_x)?),
        f32::from(u16::try_from(bust_box.max_x)?),
    );
    assert!(
        bust_box.min_y >= 2 && (bust_mid_x - 320.0).abs() < 64.0,
        "{bust_box:?}"
    );

    let (close_state, _) = reduce(
        &base_state,
        AppEvent::SelectCameraPreset(CameraPresetSlot::Slot2),
    );
    let close_box = measure_silhouette(&renderer.render_and_readback(&close_state, 0.016)?)
        .ok_or("no close")?;
    assert!(close_box.min_y >= 1, "{close_box:?}");

    let (full_state, _) = reduce(
        &base_state,
        AppEvent::SelectCameraPreset(CameraPresetSlot::Slot3),
    );
    let full_box =
        measure_silhouette(&renderer.render_and_readback(&full_state, 0.016)?).ok_or("no full")?;
    assert!(
        full_box.min_y >= 3
            && full_box.max_y <= 356
            && full_box.min_x >= 3
            && full_box.max_x <= 636
            && (full_box.max_y - full_box.min_y) >= 180,
        "Full Body clipped: {full_box:?}"
    );
    assert!(
        close_state.camera.distance < base_state.camera.distance
            && base_state.camera.distance < full_state.camera.distance
    );
    Ok(())
}

#[tokio::test]
async fn renders_etoile5_full_body_unclipped_in_vertical_9x16_shorts()
-> Result<(), Box<dyn std::error::Error>> {
    let Some((mut renderer, mut state)) = init_etoile5_scene(360, 640).await? else {
        return Ok(());
    };
    (state, _) = reduce(
        &state,
        AppEvent::SetAspectRatio(AspectRatioPreset::Vertical9x16),
    );
    (state, _) = reduce(
        &state,
        AppEvent::SelectCameraPreset(CameraPresetSlot::Slot3),
    );

    let box_9x16 =
        measure_silhouette(&renderer.render_and_readback(&state, 0.016)?).ok_or("no 9:16")?;
    assert!(
        box_9x16.min_x >= 3
            && box_9x16.max_x <= 356
            && box_9x16.min_y >= 3
            && box_9x16.max_y <= 636,
        "9:16 Full Body clipped: {box_9x16:?}"
    );
    Ok(())
}
