//! Headless `1600x1000` Studio E2E tests for live UDP OSC, Ghost Bars, Neutral Calibration,
//! and 3D Bone Mirror Symmetry (`206c`).

mod e2e_harness;
#[path = "e2e_harness/tracking.rs"]
mod tracking;
#[path = "e2e_harness/tracking_metrics.rs"]
mod tracking_metrics;

use std::path::PathBuf;

use e2e_harness::filmstrip::{FilmstripPanel, write_contact_sheet};
use e2e_harness::pixels::{PixelRect, region_mean_diff};
use e2e_harness::{
    E2E_H, E2E_W, click_at, control_center, control_point, find_control, init_calibration_studio,
    settle_frames,
};
use tracking::{
    drag_ghost_threshold, open_avatar_screen_04, open_face_screen_06, receive_real_udp_osc_events,
};
use tracking_metrics::{
    count_solarized_green_pixels, magenta_visor_centroid_x, measure_ghost_bar_fill_ratio,
    opaque_centroid,
};
use vstrem::studio_driver::StudioFrameResult;
use vstrem_domain::HumanoidBone;

fn mk_panel<'a>(label: &'a str, r: &'a StudioFrameResult) -> FilmstripPanel<'a> {
    FilmstripPanel {
        label,
        src_w: E2E_W,
        src_h: E2E_H,
        rgba: &r.rgba,
    }
}

const fn arm_regions(w: u32, h: u32) -> (PixelRect, PixelRect) {
    let y0 = h * 20 / 100;
    let y1 = h * 85 / 100;
    let left = PixelRect {
        x0: w * 12 / 100,
        y0,
        x1: w * 38 / 100,
        y1,
    };
    let right = PixelRect {
        x0: w * 62 / 100,
        y0,
        x1: w * 88 / 100,
        y1,
    };
    (left, right)
}

#[test]
fn e2e_udp_osc_ghost_bar_threshold_trigger_and_morph_aa() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f06 = open_face_screen_06(&mut driver, &mut actor)?;
    let osc_events = receive_real_udp_osc_events(0.72, 25.0)?;
    assert!(osc_events.len() >= 3);
    for ev in osc_events {
        actor.apply_external_event(ev, true);
    }

    let jaw_ctrl = find_control(&f06.solved, 5609)?;
    let f_blocked = drag_ghost_threshold(&mut driver, &mut actor, jaw_ctrl, 0.85)?;
    let fill = measure_ghost_bar_fill_ratio(&f_blocked.rgba, jaw_ctrl, 0.85);
    assert!(
        (0.62..=0.82).contains(&fill),
        "expected ~72% Cyan ghost bar fill, got {fill:.3}"
    );
    let tile_ctrl = find_control(&f_blocked.solved, 5605)?;
    assert_eq!(count_solarized_green_pixels(&f_blocked.rgba, tile_ctrl), 0);
    let st_closed = driver.readback_staged_target()?;

    let f_open = drag_ghost_threshold(&mut driver, &mut actor, jaw_ctrl, 0.50)?;
    assert!(count_solarized_green_pixels(&f_open.rgba, tile_ctrl) > 40);
    let st_open = driver.readback_staged_target()?;
    let mouth_band = PixelRect {
        x0: st_open.width * 35 / 100,
        y0: st_open.height * 55 / 100,
        x1: st_open.width * 65 / 100,
        y1: st_open.height * 90 / 100,
    };
    let diff = region_mean_diff(&st_closed.rgba, &st_open.rgba, st_open.width, mouth_band);
    assert!(
        diff > 0.8,
        "expected morph `aa` mouth pixel change, got diff={diff:.3}"
    );
    Ok(())
}

#[test]
fn visual_calibrate_neutral_pose_recenters_yawed_head() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f06 = open_face_screen_06(&mut driver, &mut actor)?;
    let st_neutral = driver.readback_staged_target()?;
    let (x_neutral, cnt_n) =
        magenta_visor_centroid_x(&st_neutral.rgba, st_neutral.width, st_neutral.height)
            .ok_or_else(|| "missing magenta head visor at neutral".to_owned())?;
    assert!(cnt_n > 20);

    for ev in receive_real_udp_osc_events(0.0, 25.0)? {
        actor.apply_external_event(ev, true);
    }
    let f_yawed = settle_frames(&mut driver, &mut actor, 18)?;
    let st_yawed = driver.readback_staged_target()?;
    let (x_yawed, _) = magenta_visor_centroid_x(&st_yawed.rgba, st_yawed.width, st_yawed.height)
        .ok_or_else(|| "missing magenta head visor at +25deg".to_owned())?;
    assert!(
        (x_yawed - x_neutral).abs() > 10.0,
        "expected visible lateral shift at +25deg yaw: neutral={x_neutral:.1}, yawed={x_yawed:.1}"
    );

    let cal_btn = control_center(find_control(&f_yawed.solved, 5601)?);
    drop(click_at(&mut driver, &mut actor, cal_btn)?);
    let st_cal = driver.readback_staged_target()?;
    let (x_cal, _) = magenta_visor_centroid_x(&st_cal.rgba, st_cal.width, st_cal.height)
        .ok_or_else(|| "missing magenta head visor after calibration".to_owned())?;
    assert!(
        (x_cal - x_neutral).abs() < 4.5,
        "expected calibrated head back at neutral: neutral={x_neutral:.1}, cal={x_cal:.1}"
    );
    assert_eq!(f06.width, E2E_W);
    Ok(())
}

fn verify_bone_mirror_and_capture(
    driver: &mut vstrem::studio_driver::StudioFrameDriver,
    actor: &mut vstrem::actor::HeadlessActor,
) -> Result<(StudioFrameResult, StudioFrameResult), String> {
    let p5 = open_avatar_screen_04(driver, actor)?;
    assert!(actor.store().staged().tracking_tuning.bone_mirror_symmetry);
    let st_rest = driver.readback_staged_target()?;
    let (left_box, right_box) = arm_regions(st_rest.width, st_rest.height);
    let l0 = opaque_centroid(&st_rest.rgba, st_rest.width, left_box)
        .ok_or_else(|| "missing left arm pixels at rest".to_owned())?;
    let r0 = opaque_centroid(&st_rest.rgba, st_rest.width, right_box)
        .ok_or_else(|| "missing right arm pixels at rest".to_owned())?;
    assert!(l0.count > 50 && r0.count > 50);

    let z_slider = find_control(&p5.solved, 5408)?;
    let plus_pt = control_point(z_slider, 0.94, 0.72);
    let mut p6 = click_at(driver, actor, plus_pt)?;
    for _ in 0..4 {
        p6 = click_at(driver, actor, plus_pt)?;
    }
    let staged = actor.store().staged();
    let l_off = staged
        .bone_offsets
        .get(&HumanoidBone::LeftUpperArm)
        .ok_or_else(|| "missing LeftUpperArm offset".to_owned())?;
    let r_off = staged
        .bone_offsets
        .get(&HumanoidBone::RightUpperArm)
        .ok_or_else(|| "missing mirrored RightUpperArm offset".to_owned())?;
    assert!((l_off.euler_offset_rad.z + r_off.euler_offset_rad.z).abs() < 1e-4);

    let st_moved = driver.readback_staged_target()?;
    let l1 = opaque_centroid(&st_moved.rgba, st_moved.width, left_box)
        .ok_or_else(|| "missing left arm pixels after Z offset".to_owned())?;
    let r1 = opaque_centroid(&st_moved.rgba, st_moved.width, right_box)
        .ok_or_else(|| "missing right arm pixels after Z offset".to_owned())?;
    assert!(
        l1.y > l0.y + 6.0 && r1.y > r0.y + 6.0,
        "expected both arms to drop symmetrically: L {:.1}->{:.1}, R {:.1}->{:.1}",
        l0.y,
        l1.y,
        r0.y,
        r1.y
    );
    let mid_x = f32::from(u16::try_from(st_moved.width).unwrap_or(1024)) * 0.5;
    assert!(((mid_x - l1.x) - (r1.x - mid_x)).abs() < 6.0);
    Ok((p5, p6))
}

#[test]
fn visual_bone_mirror_symmetry_and_contact_sheet_filmstrip() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f06 = open_face_screen_06(&mut driver, &mut actor)?;
    for ev in receive_real_udp_osc_events(0.72, 25.0)? {
        actor.apply_external_event(ev, true);
    }
    let jaw_ctrl = find_control(&f06.solved, 5609)?;
    let p1 = drag_ghost_threshold(&mut driver, &mut actor, jaw_ctrl, 0.85)?;
    let p2 = drag_ghost_threshold(&mut driver, &mut actor, jaw_ctrl, 0.50)?;
    let p3 = settle_frames(&mut driver, &mut actor, 14)?;
    let cal_btn = control_center(find_control(&p3.solved, 5601)?);
    let p4 = click_at(&mut driver, &mut actor, cal_btn)?;
    let (p5, p6) = verify_bone_mirror_and_capture(&mut driver, &mut actor)?;

    let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/visual-diff/e2e/206c-tracking-ghostbars-bones-filmstrip.png");
    let panels = [
        mk_panel("1. OSC JAW 0.72 THR 0.85", &p1),
        mk_panel("2. THR 0.50 TRIGGERED", &p2),
        mk_panel("3. HEAD YAW +25 DEG", &p3),
        mk_panel("4. CALIBRATE NEUTRAL", &p4),
        mk_panel("5. BONES REST", &p5),
        mk_panel("6. MIRROR Z OFFSET", &p6),
    ];
    write_contact_sheet(&out_path, &panels)?;
    assert!(out_path.exists());
    Ok(())
}
