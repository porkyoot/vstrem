//! Headless `1600x1000` Studio E2E visual tests for CIELAB lighting, `MToon`, and `SpringBones` (`206b`).

#[path = "e2e_harness/appearance.rs"]
mod appearance;
#[path = "e2e_harness/appearance_metrics.rs"]
mod appearance_metrics;
mod e2e_harness;

use std::path::PathBuf;

use appearance::{
    WheelSpec, capture_light_and_mtoon_panels, click_ambiance_subnav, drag_widget,
    measure_staged_torso_halves, open_ambiance_tab, scroll_at, verify_library_turntable_isolation,
};
use appearance_metrics::{FracBox, cyan_centroid_x, frac_rect, mean_opaque_rgb};
use e2e_harness::filmstrip::{FilmstripPanel, write_contact_sheet};
use e2e_harness::{
    E2E_H, E2E_W, click_at, control_center, control_point, find_control, init_calibration_studio,
    press_key, settle_frames,
};
use glam::Vec2;
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_input::{StudioKey, StudioModifiers};
use vstrem_domain::{ShaderDebugView, ShaderPipelineMode};

const TORSO_BOX: FracBox = FracBox {
    x0: 0.45,
    x1: 0.55,
    y0: 0.38,
    y1: 0.72,
};

#[test]
fn visual_cielab_l_star_and_ab_disc_tint_neutral_torso() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f10 = open_ambiance_tab(&mut driver, &mut actor, 0.5)?;
    let picker = find_control(&f10.solved, 6004)?;
    let disc_center = control_point(picker, 0.5, 0.34);

    let down = WheelSpec {
        delta_y: -40.0,
        repeats: 14,
    };
    drop(scroll_at(&mut driver, &mut actor, disc_center, down)?);
    let low = driver.readback_staged_target()?;
    let torso = frac_rect((low.width, low.height), TORSO_BOX);
    let luma_low = mean_opaque_rgb(&low.rgba, low.width, torso).luma;

    let up = WheelSpec {
        delta_y: 40.0,
        repeats: 12,
    };
    drop(scroll_at(&mut driver, &mut actor, disc_center, up)?);
    let high = driver.readback_staged_target()?;
    let luma_high = mean_opaque_rgb(&high.rgba, high.width, torso).luma;
    assert!(luma_high > luma_low + 30.0);

    drop(click_at(
        &mut driver,
        &mut actor,
        control_point(picker, 0.34, 0.45),
    )?);
    let f_cyan = driver.readback_staged_target()?;
    let c_rgb = mean_opaque_rgb(&f_cyan.rgba, f_cyan.width, torso);
    assert!(c_rgb.b > c_rgb.r + 15.0);

    drop(click_at(
        &mut driver,
        &mut actor,
        control_point(picker, 0.64, 0.36),
    )?);
    let f_warm = driver.readback_staged_target()?;
    let w_rgb = mean_opaque_rgb(&f_warm.rgba, f_warm.width, torso);
    assert!(w_rgb.r > w_rgb.b + 15.0);
    Ok(())
}

#[test]
fn visual_key_light_orbital_sphere_flips_left_right_toon_shadow() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f10 = open_ambiance_tab(&mut driver, &mut actor, 0.5)?;
    let s_center = control_center(find_control(&f10.solved, 6005)?);

    drop(drag_widget(
        &mut driver,
        &mut actor,
        s_center,
        Vec2::new(-140.0, 0.0),
    )?);
    let (l1, r1) = measure_staged_torso_halves(&driver)?;
    assert!(l1 > r1 + 10.0);

    drop(drag_widget(
        &mut driver,
        &mut actor,
        s_center,
        Vec2::new(220.0, 0.0),
    )?);
    let (l2, r2) = measure_staged_torso_halves(&driver)?;
    assert!(r2 > l2 + 10.0);
    Ok(())
}

#[test]
fn visual_mtoon_isolate_rim_unlit_and_live_isolation() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f10 = open_ambiance_tab(&mut driver, &mut actor, 0.5)?;
    let s_center = control_center(find_control(&f10.solved, 6005)?);
    drop(drag_widget(
        &mut driver,
        &mut actor,
        s_center,
        Vec2::new(-140.0, 0.0),
    )?);

    let f11 = click_ambiance_subnav(&mut driver, &mut actor, &f10.solved, 0.84)?;
    let iso_chip = find_control(&f11.solved, 6119)?;
    drop(click_at(
        &mut driver,
        &mut actor,
        control_point(iso_chip, 0.5, 0.5),
    )?);
    assert_eq!(
        actor.store().shell().shader_debug_view,
        ShaderDebugView::IsolateRim
    );

    let st_rim = driver.readback_staged_target()?;
    let live_during = driver.readback_live_target()?;
    let center = frac_rect((st_rim.width, st_rim.height), TORSO_BOX);
    assert!(mean_opaque_rgb(&st_rim.rgba, st_rim.width, center).luma < 30.0);
    assert!(mean_opaque_rgb(&live_during.rgba, live_during.width, center).luma > 50.0);

    drop(click_at(
        &mut driver,
        &mut actor,
        control_point(iso_chip, 0.16, 0.5),
    )?);
    let pipe_chip = find_control(&f11.solved, 6101)?;
    drop(click_at(
        &mut driver,
        &mut actor,
        control_point(pipe_chip, 0.84, 0.5),
    )?);
    assert_eq!(
        actor.store().staged().mtoon.pipeline,
        ShaderPipelineMode::Unlit
    );
    let (l_u, r_u) = measure_staged_torso_halves(&driver)?;
    assert!((l_u - r_u).abs() < 6.0);
    Ok(())
}

fn verify_wind_and_turntable(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<(StudioFrameResult, StudioFrameResult), String> {
    let f_clean = press_key(driver, actor, StudioKey::Escape, StudioModifiers::NONE)?;
    let f09 = click_ambiance_subnav(driver, actor, &f_clean.solved, 0.16)?;
    let st_rest = driver.readback_staged_target()?;
    let hair_rect = frac_rect(
        (st_rest.width, st_rest.height),
        FracBox {
            x0: 0.30,
            x1: 0.70,
            y0: 0.05,
            y1: 0.48,
        },
    );
    let (x_rest, cnt) = cyan_centroid_x(&st_rest.rgba, st_rest.width, hair_rect)
        .ok_or_else(|| "no cyan springbone pixels at rest".to_owned())?;
    assert!(cnt > 50);

    let gust_btn = control_center(find_control(&f09.solved, 5910)?);
    drop(click_at(driver, actor, gust_btn)?);
    let p_gust = settle_frames(driver, actor, 25)?;
    let st_gust = driver.readback_staged_target()?;
    let (x_gust, _) = cyan_centroid_x(&st_gust.rgba, st_gust.width, hair_rect)
        .ok_or_else(|| "no cyan springbone pixels during gust".to_owned())?;
    assert!(x_gust > x_rest + 4.0);

    let wind_sw = control_center(find_control(&p_gust.solved, 5903)?);
    drop(click_at(driver, actor, wind_sw)?);
    drop(settle_frames(driver, actor, 70)?);
    let st_back = driver.readback_staged_target()?;
    let (x_back, _) = cyan_centroid_x(&st_back.rgba, st_back.width, hair_rect)
        .ok_or_else(|| "no cyan springbone pixels after wind off".to_owned())?;
    assert!((x_back - x_rest).abs() < (x_gust - x_rest).abs() * 0.5);

    verify_library_turntable_isolation(driver, actor)?;
    Ok((f09, p_gust))
}

fn mk_panel<'a>(label: &'a str, r: &'a StudioFrameResult) -> FilmstripPanel<'a> {
    FilmstripPanel {
        label,
        src_w: E2E_W,
        src_h: E2E_H,
        rgba: &r.rgba,
    }
}

#[test]
fn visual_wind_gust_displaces_cyan_springbone_and_writes_contact_sheet() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let [p1, p2, p3, p4, p5, p6] = capture_light_and_mtoon_panels(&mut driver, &mut actor)?;
    let (p7, p8) = verify_wind_and_turntable(&mut driver, &mut actor)?;
    let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/visual-diff/e2e/206b-appearance-mtoon-wind-filmstrip.png");
    let panels = [
        mk_panel("1. KEY LIGHT LEFT", &p1),
        mk_panel("2. KEY LIGHT RIGHT", &p2),
        mk_panel("3. CIELAB CYAN", &p3),
        mk_panel("4. CIELAB AMBER", &p4),
        mk_panel("5. ISOLATE RIM", &p5),
        mk_panel("6. ISOLATE SHADOW", &p6),
        mk_panel("7. WIND REST", &p7),
        mk_panel("8. WIND GUST", &p8),
    ];
    write_contact_sheet(&out_path, &panels)?;
    assert!(out_path.exists());
    Ok(())
}
