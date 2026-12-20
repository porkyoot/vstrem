//! Reusable multi-frame widget gestures and capture helpers for `206b` appearance E2E tests.

use glam::Vec2;
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_input::{StudioInputEvent, StudioKey, StudioModifiers, StudioPointerButton};
use vstrem_ui_layout::SolvedLayout;

use crate::appearance_metrics::{FracBox, frac_rect, mean_opaque_rgb};
use crate::e2e_harness::pixels::PixelRect;
use crate::e2e_harness::{click_at, control_center, control_point, find_control, press_key};

/// Multi-frame mouse drag helper for `egui` interactive widgets (`OrbitalDirectionSphere`, sliders).
pub fn drag_widget(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    start: Vec2,
    delta: Vec2,
) -> Result<StudioFrameResult, String> {
    let steps = 8_u8;
    drop(driver.step_headless(
        actor,
        &[
            StudioInputEvent::PointerMoved(start),
            StudioInputEvent::PointerButton {
                button: StudioPointerButton::Primary,
                pressed: true,
            },
        ],
        0.016,
    )?);
    for i in 1..=steps {
        let t = f32::from(i) / f32::from(steps);
        drop(driver.step_headless(
            actor,
            &[StudioInputEvent::PointerMoved(start + delta * t)],
            0.016,
        )?);
    }
    drop(driver.step_headless(
        actor,
        &[StudioInputEvent::PointerButton {
            button: StudioPointerButton::Primary,
            pressed: false,
        }],
        0.016,
    )?);
    driver.step_headless(actor, &[], 0.016)
}

/// Repeated mouse wheel gesture parameters for [`scroll_at`].
#[derive(Debug, Clone, Copy)]
pub struct WheelSpec {
    pub delta_y: f32,
    pub repeats: usize,
}

/// Sends repeated mouse wheel ticks at `pos`.
pub fn scroll_at(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    pos: Vec2,
    wheel: WheelSpec,
) -> Result<StudioFrameResult, String> {
    for _ in 0..wheel.repeats {
        drop(driver.step_headless(
            actor,
            &[
                StudioInputEvent::PointerMoved(pos),
                StudioInputEvent::MouseWheel {
                    delta_y: wheel.delta_y,
                },
            ],
            0.016,
        )?);
    }
    driver.step_headless(actor, &[], 0.016)
}

/// Clicks one of the 3 `Ambiance` sub-navigation tabs (`0.16` Wind, `0.50` CIELAB, `0.84` `MToon`).
pub fn click_ambiance_subnav(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    solved: &SolvedLayout,
    fx: f32,
) -> Result<StudioFrameResult, String> {
    let subnav = find_control(solved, 5040)?;
    click_at(driver, actor, control_point(subnav, fx, 0.5))
}

/// Opens Destination 4 (`Ambiance`) via `Alt+4` and selects the sub-tab at `fx`.
pub fn open_ambiance_tab(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    fx: f32,
) -> Result<StudioFrameResult, String> {
    let f_amb = press_key(driver, actor, StudioKey::Digit(4), StudioModifiers::ALT)?;
    click_ambiance_subnav(driver, actor, &f_amb.solved, fx)
}

/// Measures `(left_luma, right_luma)` across the symmetric beveled front torso in `StagedTarget`.
pub fn measure_staged_torso_halves(driver: &StudioFrameDriver) -> Result<(f32, f32), String> {
    let st = driver.readback_staged_target()?;
    let left = frac_rect(
        (st.width, st.height),
        FracBox {
            x0: 0.43,
            x1: 0.49,
            y0: 0.38,
            y1: 0.72,
        },
    );
    let right = frac_rect(
        (st.width, st.height),
        FracBox {
            x0: 0.51,
            x1: 0.57,
            y0: 0.38,
            y1: 0.72,
        },
    );
    Ok((
        mean_opaque_rgb(&st.rgba, st.width, left).luma,
        mean_opaque_rgb(&st.rgba, st.width, right).luma,
    ))
}

/// Captures panels 1..6 (`Light Left/Right`, `CIELAB Cyan/Amber`, `Isolate Rim/Shadow`) for `206b`.
pub fn capture_light_and_mtoon_panels(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<[StudioFrameResult; 6], String> {
    let f10 = open_ambiance_tab(driver, actor, 0.5)?;
    let sphere = control_center(find_control(&f10.solved, 6005)?);
    let picker = find_control(&f10.solved, 6004)?;
    let p1 = drag_widget(driver, actor, sphere, Vec2::new(-140.0, 0.0))?;
    let p2 = drag_widget(driver, actor, sphere, Vec2::new(220.0, 0.0))?;
    let p3 = click_at(driver, actor, control_point(picker, 0.34, 0.45))?;
    let p4 = click_at(driver, actor, control_point(picker, 0.64, 0.36))?;
    let p_mtoon = click_ambiance_subnav(driver, actor, &p4.solved, 0.84)?;
    let iso_chip = find_control(&p_mtoon.solved, 6119)?;
    let p5 = click_at(driver, actor, control_point(iso_chip, 0.5, 0.5))?;
    let p6 = click_at(driver, actor, control_point(iso_chip, 0.84, 0.5))?;
    drop(click_at(driver, actor, control_point(iso_chip, 0.16, 0.5))?);
    Ok([p1, p2, p3, p4, p5, p6])
}

/// Verifies `screen-02` turntable rotates `StagedTarget` without affecting `LiveTarget`.
pub fn verify_library_turntable_isolation(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<(), String> {
    let f02 = press_key(driver, actor, StudioKey::Digit(2), StudioModifiers::ALT)?;
    let live_b = driver.readback_live_target()?;
    let staged_b = driver.readback_staged_target()?;
    let play_pos = control_point(find_control(&f02.solved, 5210)?, 0.5, 0.5);
    drop(click_at(driver, actor, play_pos)?);
    drop(crate::e2e_harness::settle_frames(driver, actor, 20)?);
    let live_a = driver.readback_live_target()?;
    let staged_a = driver.readback_staged_target()?;
    let full = PixelRect {
        x0: 0,
        y0: 0,
        x1: live_b.width,
        y1: live_b.height,
    };
    let live_diff = crate::e2e_harness::pixels::region_mean_diff(
        &live_b.rgba,
        &live_a.rgba,
        live_b.width,
        full,
    );
    let staged_diff = crate::e2e_harness::pixels::region_mean_diff(
        &staged_b.rgba,
        &staged_a.rgba,
        staged_b.width,
        full,
    );
    assert!(live_diff < 1.0 && staged_diff > 1.0);
    Ok(())
}

#[test]
fn wheel_spec_stores_delta_and_repeats() {
    let spec = WheelSpec {
        delta_y: -40.0,
        repeats: 12,
    };
    assert!((spec.delta_y + 40.0).abs() < f32::EPSILON);
    assert_eq!(spec.repeats, 12);
}
