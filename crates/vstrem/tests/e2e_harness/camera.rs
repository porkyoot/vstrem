//! Reusable camera orbit, preset area, and VR click gesture helpers for `206a` E2E tests.

use glam::Vec2;
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_input::{StudioInputEvent, StudioKey, StudioModifiers, StudioPointerButton};
use vstrem_ui_layout::ControlBounds;

use crate::e2e_harness::pixels::{PixelRect, count_opaque_pixels};
use crate::e2e_harness::{
    click_at, control_center, control_point, find_control, press_key, settle_frames,
};

/// Converts a solved control into a clamped [`PixelRect`] with optional inset.
pub fn control_pixel_rect(ctrl: ControlBounds, inset: f32, bounds: (u32, u32)) -> PixelRect {
    let x0 = vstrem_tokens::f32_to_u32_round_clamped((ctrl.x + inset).max(0.0), bounds.0);
    let y0 = vstrem_tokens::f32_to_u32_round_clamped((ctrl.y + inset).max(0.0), bounds.1);
    let x1 =
        vstrem_tokens::f32_to_u32_round_clamped((ctrl.x + ctrl.width - inset).max(0.0), bounds.0);
    let y1 =
        vstrem_tokens::f32_to_u32_round_clamped((ctrl.y + ctrl.height - inset).max(0.0), bounds.1);
    PixelRect {
        x0: x0.min(x1),
        y0: y0.min(y1),
        x1: x1.max(x0),
        y1: y1.max(y0),
    }
}

/// Simulates a smooth horizontal/vertical primary mouse drag from `start` by `delta`.
pub fn drag_viewport(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    start: Vec2,
    delta: Vec2,
) -> Result<StudioFrameResult, String> {
    let steps = 6_u8;
    let mut events = vec![
        StudioInputEvent::PointerMoved(start),
        StudioInputEvent::PointerButton {
            button: StudioPointerButton::Primary,
            pressed: true,
        },
    ];
    for i in 1..=steps {
        let t = f32::from(i) / f32::from(steps);
        events.push(StudioInputEvent::PointerMoved(start + delta * t));
    }
    events.push(StudioInputEvent::PointerButton {
        button: StudioPointerButton::Primary,
        pressed: false,
    });
    drop(driver.step_headless(actor, &events, 0.016)?);
    driver.step_headless(actor, &[], 0.016)
}

/// Captures the first 4 filmstrip panels (`yaw=0`, `+90`, `180`, `Close-Up 9:16`) and restores Bust 16:9.
pub fn capture_live_orbit_and_portrait_panels(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<[StudioFrameResult; 4], String> {
    let p1 = driver.step_headless(actor, &[], 0.016)?;
    let center = control_center(find_control(&p1.solved, 5011)?);
    let p2 = drag_viewport(driver, actor, center, Vec2::new(180.0, 0.0))?;
    let p3 = drag_viewport(driver, actor, center, Vec2::new(180.0, 0.0))?;
    drop(press_key(
        driver,
        actor,
        StudioKey::KeyR,
        StudioModifiers::NONE,
    )?);
    drop(settle_frames(driver, actor, 70)?);
    let ratio = find_control(&p1.solved, 5160)?;
    drop(click_at(driver, actor, control_point(ratio, 0.96, 0.5))?);
    drop(press_key(
        driver,
        actor,
        StudioKey::Function(2),
        StudioModifiers::NONE,
    )?);
    let p4 = settle_frames(driver, actor, 70)?;
    drop(press_key(
        driver,
        actor,
        StudioKey::Function(1),
        StudioModifiers::NONE,
    )?);
    drop(click_at(driver, actor, control_point(ratio, 0.25, 0.5))?);
    drop(settle_frames(driver, actor, 70)?);
    Ok([p1, p2, p3, p4])
}

/// Measures opaque `LiveTarget` pixel area after clicking a camera preset button and settling.
pub fn measure_preset_area(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    pos: Vec2,
) -> Result<usize, String> {
    drop(click_at(driver, actor, pos)?);
    drop(settle_frames(driver, actor, 70)?);
    Ok(count_opaque_pixels(&driver.readback_live_target()?.rgba))
}

/// Simulates a trembling VR click (`±5px` jitter under the `8dp` hysteresis threshold).
pub fn send_trembling_vr_click(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    pos: Vec2,
) -> Result<(), String> {
    drop(driver.step_headless(
        actor,
        &[
            StudioInputEvent::PointerMoved(pos),
            StudioInputEvent::PointerButton {
                button: StudioPointerButton::Primary,
                pressed: true,
            },
            StudioInputEvent::PointerMoved(pos + Vec2::new(5.0, -4.0)),
            StudioInputEvent::PointerMoved(pos + Vec2::new(-5.0, 4.0)),
        ],
        0.016,
    )?);
    drop(driver.step_headless(
        actor,
        &[StudioInputEvent::PointerButton {
            button: StudioPointerButton::Primary,
            pressed: false,
        }],
        0.016,
    )?);
    Ok(())
}

#[test]
fn control_pixel_rect_insets_and_clamps_bounds() {
    let ctrl = ControlBounds {
        id: vstrem_ui_layout::WidgetId(1),
        label: vstrem_i18n::I18nKey::NavLive,
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 40.0,
        min_hit_height: 56.0,
        z_layer: vstrem_ui_layout::ZLayer::Chrome,
    };
    let r = control_pixel_rect(ctrl, 5.0, (1600, 1000));
    assert_eq!((r.x0, r.x1), (15, 105));
    assert_eq!((r.y0, r.y1), (25, 55));
}
