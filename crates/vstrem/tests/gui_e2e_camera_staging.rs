//! Headless `1600x1000` Studio E2E visual + mouse/keyboard tests (`206a`).

#[path = "e2e_harness/camera.rs"]
mod camera;
mod e2e_harness;

use std::path::PathBuf;

use camera::{
    capture_live_orbit_and_portrait_panels, control_pixel_rect, drag_viewport, measure_preset_area,
    send_trembling_vr_click,
};
use e2e_harness::filmstrip::{FilmstripPanel, write_contact_sheet};
use e2e_harness::pixels::{
    PixelRect, analyze_region_colors, count_opaque_pixels, region_mean_diff,
};
use e2e_harness::{
    E2E_H, E2E_W, click_at, control_center, control_point, find_control, init_calibration_studio,
    press_key, settle_frames,
};
use glam::Vec2;
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_input::{StudioInputEvent, StudioKey, StudioModifiers};
use vstrem_domain::{AspectRatioPreset, CameraProjection, PointerDensityMode};

#[test]
fn visual_orbit_mouse_drag_rotates_asymmetric_calibration_vrm() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f0 = driver.step_headless(&mut actor, &[], 0.016)?;
    let stage = find_control(&f0.solved, 5011)?;
    let stage_rect = control_pixel_rect(stage, 80.0, (E2E_W, E2E_H));
    let c0 = analyze_region_colors(&f0.rgba, E2E_W, stage_rect);
    assert!(c0.red > 200 && c0.blue > 200);
    assert!(c0.red.abs_diff(c0.blue) * 4 < c0.red.max(c0.blue));
    assert_eq!(c0.yellow, 0);

    let center = control_center(stage);
    let f90 = drag_viewport(&mut driver, &mut actor, center, Vec2::new(180.0, 0.0))?;
    let c90 = analyze_region_colors(&f90.rgba, E2E_W, stage_rect);
    assert!(c90.blue > c90.red * 3);

    let f180 = drag_viewport(&mut driver, &mut actor, center, Vec2::new(180.0, 0.0))?;
    let c180 = analyze_region_colors(&f180.rgba, E2E_W, stage_rect);
    assert!(c180.yellow > 500);
    Ok(())
}

#[test]
fn visual_zoom_presets_and_aspect_ratio_brackets_work_via_mouse_and_keys() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f_bust = driver.step_headless(&mut actor, &[], 0.016)?;
    let bust_px = count_opaque_pixels(&driver.readback_live_target()?.rgba);
    let stage_center = control_center(find_control(&f_bust.solved, 5011)?);
    drop(driver.step_headless(
        &mut actor,
        &[
            StudioInputEvent::PointerMoved(stage_center),
            StudioInputEvent::MouseWheel { delta_y: 2.0 },
        ],
        0.016,
    )?);
    assert!(count_opaque_pixels(&driver.readback_live_target()?.rgba) > bust_px);

    let close_pos = control_center(find_control(&f_bust.solved, 5103)?);
    let full_pos = control_center(find_control(&f_bust.solved, 5104)?);
    let close_px = measure_preset_area(&mut driver, &mut actor, close_pos)?;
    let full_px = measure_preset_area(&mut driver, &mut actor, full_pos)?;
    assert!(close_px > bust_px && bust_px > full_px);

    drop(press_key(
        &mut driver,
        &mut actor,
        StudioKey::Function(2),
        StudioModifiers::NONE,
    )?);
    drop(settle_frames(&mut driver, &mut actor, 70)?);
    assert!(count_opaque_pixels(&driver.readback_live_target()?.rgba) > full_px);

    let ratio_ctrl = find_control(&f_bust.solved, 5160)?;
    let f_port = click_at(
        &mut driver,
        &mut actor,
        control_point(ratio_ctrl, 0.96, 0.5),
    )?;
    assert_eq!(
        actor.store().live().camera.aspect_ratio,
        AspectRatioPreset::Vertical9x16
    );
    let stage_rect = control_pixel_rect(find_control(&f_port.solved, 5011)?, 16.0, (E2E_W, E2E_H));
    assert!(region_mean_diff(&f_bust.rgba, &f_port.rgba, E2E_W, stage_rect) > 1.5);
    Ok(())
}

#[test]
fn z_layer_chrome_occludes_stage_and_vr_stabilizer_absorbs_5px_tremor() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f0 = driver.step_headless(&mut actor, &[], 0.016)?;
    let cam_before = actor.store().live().camera;
    let wind_pod = control_center(find_control(&f0.solved, 5131)?);
    drop(driver.step_headless(
        &mut actor,
        &[
            StudioInputEvent::PointerMoved(wind_pod),
            StudioInputEvent::MouseWheel { delta_y: 3.0 },
        ],
        0.016,
    )?);
    drop(drag_viewport(
        &mut driver,
        &mut actor,
        wind_pod,
        Vec2::new(80.0, 20.0),
    )?);
    assert!((actor.store().live().camera.yaw_rad - cam_before.yaw_rad).abs() < 1e-5);
    assert!((actor.store().live().camera.distance - cam_before.distance).abs() < 1e-5);

    drop(
        actor
            .store_mut()
            .apply_edit(|s| s.pointer.mode = PointerDensityMode::Vr),
    );
    send_trembling_vr_click(
        &mut driver,
        &mut actor,
        control_center(find_control(&f0.solved, 5151)?),
    )?;
    assert_eq!(
        actor.store().live().camera.projection,
        CameraProjection::Orthographic
    );
    Ok(())
}

fn verify_staging_isolation_and_commit(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<(StudioFrameResult, StudioFrameResult), String> {
    let live_before = driver.readback_live_target()?;
    let live_rect = PixelRect {
        x0: 0,
        y0: 0,
        x1: live_before.width,
        y1: live_before.height,
    };
    let f_av = press_key(driver, actor, StudioKey::Digit(2), StudioModifiers::ALT)?;
    let pip_rect = control_pixel_rect(find_control(&f_av.solved, 5022)?, 34.0, (E2E_W, E2E_H));
    let pip_before = analyze_region_colors(&f_av.rgba, E2E_W, pip_rect);
    let av_stage = find_control(&f_av.solved, 5011)?;
    let p5 = drag_viewport(
        driver,
        actor,
        control_center(av_stage),
        Vec2::new(180.0, 0.0),
    )?;

    let commit_bar = find_control(&p5.solved, 5021)?;
    let st_stats = analyze_region_colors(
        &p5.rgba,
        E2E_W,
        control_pixel_rect(av_stage, 80.0, (E2E_W, E2E_H)),
    );
    assert!(st_stats.blue > st_stats.red * 3);
    assert!(region_mean_diff(&f_av.rgba, &p5.rgba, E2E_W, pip_rect) < 2.0);
    let live_during = driver.readback_live_target()?;
    assert!(
        region_mean_diff(
            &live_before.rgba,
            &live_during.rgba,
            live_before.width,
            live_rect
        ) < 1.0
    );

    let p6 = click_at(driver, actor, control_point(commit_bar, 0.78, 0.5))?;
    assert!(find_control(&p6.solved, 5021).is_err());
    let pip_after = analyze_region_colors(&p6.rgba, E2E_W, pip_rect);
    assert!(pip_after.blue > pip_after.red * 2 && pip_after.blue > pip_before.blue);
    Ok((p5, p6))
}

#[test]
fn safe_stream_staging_isolates_live_pip_and_writes_contact_sheet() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let [p1, p2, p3, p4] = capture_live_orbit_and_portrait_panels(&mut driver, &mut actor)?;
    let (p5, p6) = verify_staging_isolation_and_commit(&mut driver, &mut actor)?;
    let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/visual-diff/e2e/206a-camera-and-staging-filmstrip.png");
    let panels = [
        FilmstripPanel {
            label: "1. YAW 0 FRONT",
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &p1.rgba,
        },
        FilmstripPanel {
            label: "2. DRAG +90 BLUE",
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &p2.rgba,
        },
        FilmstripPanel {
            label: "3. YAW 180 YELLOW",
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &p3.rgba,
        },
        FilmstripPanel {
            label: "4. CLOSEUP 9:16",
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &p4.rgba,
        },
        FilmstripPanel {
            label: "5. STAGED 90 VS PIP 0",
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &p5.rgba,
        },
        FilmstripPanel {
            label: "6. COMMITTED PIP 90",
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &p6.rgba,
        },
    ];
    write_contact_sheet(&out_path, &panels)?;
    assert!(out_path.exists());
    Ok(())
}
