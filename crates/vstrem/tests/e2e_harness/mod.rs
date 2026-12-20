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
