//! Headless E2E `taffy`-driven input gesture harness.

pub mod filmstrip;
pub mod pixels;

use glam::Vec2;
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_input::{
    StudioInputEvent, StudioKey, StudioKeyPress, StudioModifiers, StudioPointerButton,
};
use vstrem_adapters::{build_asymmetric_calibration_vrm, load_vrm_bytes};
use vstrem_ui_layout::{ControlBounds, SolvedLayout};

/// Canvas width for the Studio E2E harness (`1600x1000`).
pub const E2E_W: u32 = 1600;
/// Canvas height for the Studio E2E harness (`1600x1000`).
pub const E2E_H: u32 = 1000;

/// Creates a headless [`StudioFrameDriver`] + [`HeadlessActor`] loaded with the asymmetric calibration VRM.
pub fn init_calibration_studio() -> Result<Option<(StudioFrameDriver, HeadlessActor)>, String> {
    let Ok(mut driver) = StudioFrameDriver::new_headless(E2E_W, E2E_H) else {
        return Ok(None);
    };
    let asset = load_vrm_bytes(&build_asymmetric_calibration_vrm()).map_err(|e| e.to_string())?;
    driver.load_avatar(asset);
    Ok(Some((driver, HeadlessActor::new(None))))
}

/// Finds a solved control by [`vstrem_ui_layout::WidgetId`] numeric value.
pub fn find_control(solved: &SolvedLayout, id: u64) -> Result<ControlBounds, String> {
    solved
        .controls
        .iter()
        .find(|c| c.id.0 == id)
        .copied()
        .ok_or_else(|| format!("missing control WidgetId({id})"))
}

/// Returns the center `(x, y)` of `ctrl`.
pub const fn control_center(ctrl: ControlBounds) -> Vec2 {
    Vec2::new(
        ctrl.width.mul_add(0.5, ctrl.x),
        ctrl.height.mul_add(0.5, ctrl.y),
    )
}

/// Returns a point inside `ctrl` at normalized `(fx, fy)` in `[0.0, 1.0]`.
pub const fn control_point(ctrl: ControlBounds, fx: f32, fy: f32) -> Vec2 {
    Vec2::new(
        ctrl.width.mul_add(fx, ctrl.x),
        ctrl.height.mul_add(fy, ctrl.y),
    )
}

/// Simulates a primary mouse click at `pos` across headless frames.
pub fn click_at(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    pos: Vec2,
) -> Result<StudioFrameResult, String> {
    drop(driver.step_headless(
        actor,
        &[
            StudioInputEvent::PointerMoved(pos),
            StudioInputEvent::PointerButton {
                button: StudioPointerButton::Primary,
                pressed: true,
            },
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
    driver.step_headless(actor, &[], 0.016)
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

/// Sends a single key press shortcut and steps one settle frame.
pub fn press_key(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    key: StudioKey,
    mods: StudioModifiers,
) -> Result<StudioFrameResult, String> {
    drop(driver.step_headless(
        actor,
        &[StudioInputEvent::KeyDown(StudioKeyPress { key, mods })],
        0.016,
    )?);
    driver.step_headless(actor, &[], 0.016)
}

/// Steps `frames` settle ticks (used for spring camera preset transitions).
pub fn settle_frames(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    frames: usize,
) -> Result<StudioFrameResult, String> {
    for _ in 0..frames.saturating_sub(1) {
        drop(driver.step_headless(actor, &[], 0.016)?);
    }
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
    Ok(pixels::count_opaque_pixels(
        &driver.readback_live_target()?.rgba,
    ))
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
fn control_point_interpolates_bounds_accurately() {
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
    assert_eq!(control_center(ctrl), Vec2::new(60.0, 40.0));
    assert_eq!(control_point(ctrl, 0.75, 0.25), Vec2::new(85.0, 30.0));
}
