//! Headless `1600x1000` Studio visual E2E test for `screen-06` live `vstrem-camd` camera feed,
//! `FaceRoi` yellow frame, 468-point anatomical face mesh, dual 3D pose axes, and `Webcam <-> VMC/OSC` toggle.

#[path = "e2e_harness/camd_fixture.rs"]
mod camd_fixture;
mod e2e_harness;

use std::path::PathBuf;

use camd_fixture::{RgbMatch, count_matching_rgb_pixels, stage_pixel_rect, synthetic_debug_frame};
use e2e_harness::filmstrip::{FilmstripPanel, write_contact_sheet};
use e2e_harness::pixels::{PixelRect, region_mean_diff};
use e2e_harness::{
    E2E_H, E2E_W, click_at, control_point, find_control, init_calibration_studio, press_key,
    settle_frames,
};
use vstrem::studio_driver::StudioFrameResult;
use vstrem::studio_input::{StudioKey, StudioModifiers};
use vstrem_domain::FaceCameraSource;
use vstrem_tokens::PaletteTokens;

fn mk_panel<'a>(label: &'a str, r: &'a StudioFrameResult) -> FilmstripPanel<'a> {
    FilmstripPanel {
        label,
        src_w: E2E_W,
        src_h: E2E_H,
        rgba: &r.rgba,
    }
}

fn assert_tracked_and_hold_pixels(
    f_webcam: &StudioFrameResult,
    f_hold: &StudioFrameResult,
    stage_box: PixelRect,
    palettes: &PaletteTokens,
) {
    let y = palettes.solarized_dark.warning.to_srgb8();
    let g = palettes.solarized_dark.secondary.to_srgb8();
    let r = palettes.solarized_dark.error.to_srgb8();
    let y_m = RgbMatch {
        target: [y.r, y.g, y.b],
        tol: 28,
    };
    let g_m = RgbMatch {
        target: [g.r, g.g, g.b],
        tol: 34,
    };
    let r_m = RgbMatch {
        target: [r.r, r.g, r.b],
        tol: 38,
    };
    let bg_m = RgbMatch {
        target: [7, 44, 54],
        tol: 14,
    };
    assert!(count_matching_rgb_pixels(&f_webcam.rgba, E2E_W, stage_box, y_m) > 200);
    assert!(count_matching_rgb_pixels(&f_webcam.rgba, E2E_W, stage_box, g_m) > 180);
    assert!(count_matching_rgb_pixels(&f_webcam.rgba, E2E_W, stage_box, bg_m) > 10_000);
    assert!(count_matching_rgb_pixels(&f_hold.rgba, E2E_W, stage_box, r_m) > 150);
}

fn verify_webcam_vmc_toggle(
    driver: &mut vstrem::studio_driver::StudioFrameDriver,
    actor: &mut vstrem::actor::HeadlessActor,
    stage_box: PixelRect,
) -> Result<StudioFrameResult, String> {
    driver
        .camd_feed
        .inject_frame(Some(synthetic_debug_frame(3, true)));
    let f_back = settle_frames(driver, actor, 2)?;
    let chip = find_control(&f_back.solved, 5611)?;
    let f_vmc = click_at(driver, actor, control_point(chip, 0.78, 0.50))?;
    assert_eq!(
        actor.store().staged().tracking_tuning.camera_source,
        FaceCameraSource::Vmc
    );
    assert!(region_mean_diff(&f_back.rgba, &f_vmc.rgba, E2E_W, stage_box) > 4.0);
    let chip_vmc = find_control(&f_vmc.solved, 5611)?;
    let _f_re = click_at(driver, actor, control_point(chip_vmc, 0.22, 0.50))?;
    assert_eq!(
        actor.store().staged().tracking_tuning.camera_source,
        FaceCameraSource::Webcam
    );
    Ok(f_vmc)
}

#[test]
fn e2e_screen_06_camd_face_mesh_roi_and_webcam_vmc_toggle() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let palettes = PaletteTokens::embedded().map_err(|e| e.to_string())?;
    let f_waiting = press_key(
        &mut driver,
        &mut actor,
        StudioKey::Digit(3),
        StudioModifiers::ALT,
    )?;
    assert_eq!(
        actor.store().staged().tracking_tuning.camera_source,
        FaceCameraSource::Webcam
    );
    let stage_box = stage_pixel_rect(&find_control(&f_waiting.solved, 5011)?);

    driver
        .camd_feed
        .inject_frame(Some(synthetic_debug_frame(1, true)));
    let f_webcam = settle_frames(&mut driver, &mut actor, 3)?;
    driver
        .camd_feed
        .inject_frame(Some(synthetic_debug_frame(2, false)));
    let f_hold = settle_frames(&mut driver, &mut actor, 2)?;
    assert_tracked_and_hold_pixels(&f_webcam, &f_hold, stage_box, &palettes);

    let f_vmc = verify_webcam_vmc_toggle(&mut driver, &mut actor, stage_box)?;
    let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/visual-diff/e2e/screen-06-camd-face-mesh-filmstrip.png");
    let panels = [
        mk_panel("1. CAMD WAITING", &f_waiting),
        mk_panel("2. WEBCAM TRACKED + 468 MESH", &f_webcam),
        mk_panel("3. WEBCAM HOLD (RED MESH)", &f_hold),
        mk_panel("4. VMC/OSC 3D STAGE", &f_vmc),
    ];
    write_contact_sheet(&out_path, &panels)?;
    assert!(out_path.exists());
    Ok(())
}
