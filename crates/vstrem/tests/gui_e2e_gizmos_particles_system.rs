//! Headless `1600x1000` Studio E2E tests for 3D Gizmo Picking, GPU Particles,
//! and System Kitty TUI (`206d`).

mod e2e_harness;
#[path = "e2e_harness/gizmo_ops.rs"]
mod gizmo_ops;
#[path = "e2e_harness/gizmo_scenarios.rs"]
mod gizmo_scenarios;

use std::path::PathBuf;

use e2e_harness::filmstrip::{FilmstripPanel, write_contact_sheet};
use e2e_harness::pixels::region_mean_diff;
use e2e_harness::{
    E2E_H, E2E_W, click_at, control_center, find_control, init_calibration_studio, settle_frames,
};
use gizmo_ops::generate_14_screen_dashboard;
use gizmo_scenarios::{
    full_rect, run_bone_gizmo_pick, run_gaze_reticle_pick, run_prop_gizmo_pick,
    run_system_tui_scenario,
};
use vstrem::studio_driver::StudioFrameResult;
use vstrem_domain::{PropsFxSubView, StudioRoute};
use vstrem_ui_layout::TuiLogFilterLevel;

fn mk_panel<'a>(label: &'a str, r: &'a StudioFrameResult) -> FilmstripPanel<'a> {
    FilmstripPanel {
        label,
        src_w: E2E_W,
        src_h: E2E_H,
        rgba: &r.rgba,
    }
}

#[test]
fn e2e_3d_gizmo_mouse_picking_bone_gaze_and_prop() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f_bone = run_bone_gizmo_pick(&mut driver, &mut actor)?;
    let f_gaze = run_gaze_reticle_pick(&mut driver, &mut actor)?;
    let f_prop = run_prop_gizmo_pick(&mut driver, &mut actor)?;
    assert_eq!(
        (f_bone.width, f_gaze.width, f_prop.width),
        (E2E_W, E2E_W, E2E_W)
    );
    assert!(actor.store().has_staged_changes());
    Ok(())
}

#[test]
fn e2e_gpu_particles_burst_and_ttl_extinction() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    actor
        .store_mut()
        .navigate(StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator));
    let f_rest = settle_frames(&mut driver, &mut actor, 2)?;
    let st_rest = driver.readback_staged_target()?;

    let burst_pt = control_center(find_control(&f_rest.solved, 6340)?);
    drop(click_at(&mut driver, &mut actor, burst_pt)?);
    drop(settle_frames(&mut driver, &mut actor, 10)?);
    assert_eq!(actor.store().staged().stage_fx.active.len(), 12);
    let st_burst = driver.readback_staged_target()?;
    let diff_burst = region_mean_diff(
        &st_rest.rgba,
        &st_burst.rgba,
        st_burst.width,
        full_rect(st_burst.width, st_burst.height),
    );
    assert!(
        diff_burst > 0.1,
        "expected visible GPU particles, diff={diff_burst:.3}"
    );

    for _ in 0..140 {
        drop(driver.step_headless(&mut actor, &[], 0.02)?);
    }
    assert_eq!(actor.store().staged().stage_fx.active.len(), 0);
    let st_end = driver.readback_staged_target()?;
    let diff_end = region_mean_diff(
        &st_rest.rgba,
        &st_end.rgba,
        st_end.width,
        full_rect(st_end.width, st_end.height),
    );
    assert!(
        diff_end < diff_burst * 0.5,
        "expected particles to expire cleanly"
    );
    Ok(())
}

#[test]
fn e2e_system_tui_tracing_filter_regex_and_scrubbed_export() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let f_tui = run_system_tui_scenario(&mut driver, &mut actor)?;
    assert_eq!(f_tui.width, E2E_W);
    assert_eq!(actor.tui.filter, TuiLogFilterLevel::Warn);
    assert_eq!(actor.tui.search, "secret");
    Ok(())
}

#[test]
fn e2e_206d_contact_sheet_and_14_screen_dashboard() -> Result<(), String> {
    let Some((mut driver, mut actor)) = init_calibration_studio()? else {
        return Ok(());
    };
    let p1 = run_bone_gizmo_pick(&mut driver, &mut actor)?;
    let p2 = run_gaze_reticle_pick(&mut driver, &mut actor)?;
    let p3 = run_prop_gizmo_pick(&mut driver, &mut actor)?;

    actor
        .store_mut()
        .navigate(StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator));
    let f_p = settle_frames(&mut driver, &mut actor, 2)?;
    let burst_pt = control_center(find_control(&f_p.solved, 6340)?);
    drop(click_at(&mut driver, &mut actor, burst_pt)?);
    let p4 = settle_frames(&mut driver, &mut actor, 10)?;
    for _ in 0..140 {
        drop(driver.step_headless(&mut actor, &[], 0.02)?);
    }
    let p5 = driver.step_headless(&mut actor, &[], 0.016)?;
    let p6 = run_system_tui_scenario(&mut driver, &mut actor)?;

    let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/visual-diff/e2e/206d-gizmos-particles-system-filmstrip.png");
    let panels = [
        mk_panel("1. BONE RING DRAG", &p1),
        mk_panel("2. GAZE RETICLE DRAG", &p2),
        mk_panel("3. PROP MOVE GIZMO", &p3),
        mk_panel("4. PARTICLE BURST", &p4),
        mk_panel("5. PARTICLES EXPIRED", &p5),
        mk_panel("6. SYSTEM TUI WARN", &p6),
    ];
    write_contact_sheet(&out_path, &panels)?;
    assert!(out_path.exists());

    let summary = generate_14_screen_dashboard(&mut driver, &mut actor)?;
    assert!(summary.exists());
    Ok(())
}
