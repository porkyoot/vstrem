//! Reusable 3D gizmo picking & System TUI E2E scenarios for `gui_e2e_gizmos_particles_system`.

use glam::{Vec2, Vec3};
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_input::{StudioInputEvent, StudioKey, StudioModifiers};
use vstrem_adapters::{BONE_GIZMO_RADIUS_M, PROP_GIZMO_AXIS_LEN_M, RenderedFrame};
use vstrem_domain::{AvatarSubView, FaceSubView, HumanoidBone, PropsFxSubView, StudioRoute};
use vstrem_telemetry::LogLevel;
use vstrem_ui_layout::TuiLogFilterLevel;

use crate::e2e_harness::pixels::{PixelRect, region_mean_diff};
use crate::e2e_harness::{click_at, control_center, find_control, press_key, settle_frames};
use crate::gizmo_ops::{DragPath, drag_screen, project_staged_point};

/// Returns the full-image [`PixelRect`].
pub const fn full_rect(w: u32, h: u32) -> PixelRect {
    PixelRect {
        x0: 0,
        y0: 0,
        x1: w,
        y1: h,
    }
}

fn check_pair(
    driver: &StudioFrameDriver,
    st_before: &RenderedFrame,
    live_before: &RenderedFrame,
    min_diff: f32,
) -> Result<(), String> {
    let st_after = driver.readback_staged_target()?;
    let live_after = driver.readback_live_target()?;
    let rect = full_rect(st_after.width, st_after.height);
    let staged_diff = region_mean_diff(&st_before.rgba, &st_after.rgba, st_after.width, rect);
    let live_diff = region_mean_diff(&live_before.rgba, &live_after.rgba, live_after.width, rect);
    assert!(staged_diff > min_diff, "staged_diff={staged_diff:.3}");
    assert!(
        live_diff < staged_diff,
        "live_diff={live_diff:.3} >= {staged_diff:.3}"
    );
    Ok(())
}

/// Picks the `screen-04` Z rotation ring and drags it upward.
pub fn run_bone_gizmo_pick(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<StudioFrameResult, String> {
    actor
        .store_mut()
        .navigate(StudioRoute::Avatar(AvatarSubView::BoneOffsets));
    let f0 = settle_frames(driver, actor, 2)?;
    let (live0, st0) = (
        driver.readback_live_target()?,
        driver.readback_staged_target()?,
    );
    let center = driver
        .active_gizmo_origin(actor)
        .ok_or_else(|| "missing screen-04 gizmo origin".to_owned())?;
    let p_ring = project_staged_point(actor, &f0.solved, center + Vec3::X * BONE_GIZMO_RADIUS_M)?;
    let path = DragPath {
        from: p_ring,
        to: p_ring + Vec2::new(0.0, -70.0),
        steps: 6,
    };
    let f1 = drag_screen(driver, actor, path)?;
    let staged = actor.store().staged();
    let bone = staged.tracking_tuning.selected_bone;
    assert_eq!(bone, HumanoidBone::LeftUpperArm);
    let off = staged
        .bone_offsets
        .get(&bone)
        .ok_or_else(|| "bone offset not updated".to_owned())?;
    assert!(off.euler_offset_rad.length() > 0.05);
    assert_eq!(actor.store().live().bone_offsets.len(), 0);
    check_pair(driver, &st0, &live0, 0.2)?;
    Ok(f1)
}

/// Picks the `screen-07` 3D ocular convergence reticle and drags it.
pub fn run_gaze_reticle_pick(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<StudioFrameResult, String> {
    actor
        .store_mut()
        .navigate(StudioRoute::Face(FaceSubView::EyesBlink));
    let f0 = settle_frames(driver, actor, 2)?;
    let (live0, st0) = (
        driver.readback_live_target()?,
        driver.readback_staged_target()?,
    );
    let g0 = actor.store().staged().tracking_tuning;
    let p_ret = project_staged_point(actor, &f0.solved, g0.gaze_target)?;
    let path = DragPath {
        from: p_ret,
        to: p_ret + Vec2::new(90.0, -35.0),
        steps: 6,
    };
    let f1 = drag_screen(driver, actor, path)?;
    let staged_tuning = actor.store().staged().tracking_tuning;
    assert!((staged_tuning.gaze_target - g0.gaze_target).length() > 0.05);
    let live_tuning = actor.store().live().tracking_tuning;
    assert_eq!(live_tuning.gaze_target, g0.gaze_target);
    check_pair(driver, &st0, &live0, 0.05)?;
    Ok(f1)
}

/// Picks the `screen-12` Prop Move+Scale X arrow and drags it right.
pub fn run_prop_gizmo_pick(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<StudioFrameResult, String> {
    actor
        .store_mut()
        .navigate(StudioRoute::PropsFx(PropsFxSubView::PropsAnchors));
    let f_init = settle_frames(driver, actor, 2)?;
    let f0 = click_at(
        driver,
        actor,
        control_center(find_control(&f_init.solved, 6209)?),
    )?;
    let (live0, st0) = (
        driver.readback_live_target()?,
        driver.readback_staged_target()?,
    );
    let center = driver
        .active_gizmo_origin(actor)
        .ok_or_else(|| "missing screen-12 gizmo origin".to_owned())?;
    let p_x = project_staged_point(
        actor,
        &f0.solved,
        center + Vec3::X * (PROP_GIZMO_AXIS_LEN_M * 0.65),
    )?;
    let path = DragPath {
        from: p_x,
        to: p_x + Vec2::new(85.0, 0.0),
        steps: 6,
    };
    let f1 = drag_screen(driver, actor, path)?;
    let staged = actor.store().staged();
    let moved_x = staged
        .props
        .props
        .values()
        .next()
        .map_or(0.0, |p| p.local_offset.x);
    assert!(moved_x.abs() > 0.04);
    assert_eq!(actor.store().live().props.props.len(), 0);
    check_pair(driver, &st0, &live0, 0.05)?;
    Ok(f1)
}

/// Exercises `screen-14` tracing logs, `WARN` filter chip, Regex search, scrubbed export, and staged port edit.
pub fn run_system_tui_scenario(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<StudioFrameResult, String> {
    drop(press_key(
        driver,
        actor,
        StudioKey::Digit(6),
        StudioModifiers::ALT,
    )?);
    assert_eq!(actor.store().shell().route, StudioRoute::SystemTelemetryTui);
    actor.telemetry().0.push(
        LogLevel::Info,
        "vstrem::loader",
        "loaded /home/alice/secret.vrm from 192.168.1.42",
    );
    actor.telemetry().0.push(
        LogLevel::Warn,
        "vstrem::net",
        "peer 192.168.1.42 requested /home/alice/secret.vrm",
    );
    let f0 = settle_frames(driver, actor, 2)?;
    let term = find_control(&f0.solved, 6440)?;
    let warn_chip = Vec2::new(4.0_f32.mul_add(59.0, term.x + 192.0) + 28.0, term.y + 24.0);
    drop(click_at(driver, actor, warn_chip)?);
    assert_eq!(actor.tui.filter, TuiLogFilterLevel::Warn);

    let mut events = vec![StudioInputEvent::PointerMoved(Vec2::new(
        term.x + 80.0,
        term.y + 24.0,
    ))];
    events.extend("secret".chars().map(StudioInputEvent::TextChar));
    drop(driver.step_headless(actor, &events, 0.016)?);
    let f_tui = driver.step_headless(actor, &[], 0.016)?;
    assert_eq!(actor.tui.search, "secret");

    let export_pill = Vec2::new(term.x + term.width - 112.0, term.y + 56.0);
    drop(click_at(driver, actor, export_pill)?);
    let exported = &actor.tui.last_scrubbed_export;
    assert!(exported.contains("/home/<user>/secret.vrm") && exported.contains("<ip>"));
    assert!(!exported.contains("/home/alice") && !exported.contains("192.168.1.42"));

    let live_sys = actor.store().live().system;
    drop(click_at(
        driver,
        actor,
        control_center(find_control(&f_tui.solved, 6422)?),
    )?);
    let staged_sys = actor.store().staged().system;
    assert_eq!(staged_sys.osc_in_port, live_sys.osc_in_port + 1);
    assert!(actor.store().has_staged_changes());
    Ok(f_tui)
}

#[test]
fn full_rect_covers_expected_extent() {
    let r = full_rect(640, 480);
    assert_eq!((r.x0, r.y0, r.x1, r.y1), (0, 0, 640, 480));
}
