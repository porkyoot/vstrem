//! Gamepad adapter using `gilrs` with pure axis/button normalization into [`GamepadSnapshot`].

use gilrs::{Axis, Button, EventType, Gilrs};
use glam::Vec2;
use vstrem_domain::{AppEvent, GamepadSnapshot, PeripheralRigState, UnitFloat};

/// Raw gamepad axes, triggers, and button bitmask prior to normalization.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawGamepadInput {
    /// Raw left thumbstick vector.
    pub left_stick: Vec2,
    /// Raw right thumbstick vector.
    pub right_stick: Vec2,
    /// Raw left analog trigger value.
    pub left_trigger: f32,
    /// Raw right analog trigger value.
    pub right_trigger: f32,
    /// Bitmask of currently pressed gamepad buttons.
    pub buttons_mask: u32,
}

/// Pure helper mapping raw normalized stick/trigger values into a [`GamepadSnapshot`].
#[must_use]
pub const fn build_gamepad_snapshot(raw: RawGamepadInput) -> GamepadSnapshot {
    GamepadSnapshot {
        left_stick: Vec2::new(
            raw.left_stick.x.clamp(-1.0, 1.0),
            raw.left_stick.y.clamp(-1.0, 1.0),
        ),
        right_stick: Vec2::new(
            raw.right_stick.x.clamp(-1.0, 1.0),
            raw.right_stick.y.clamp(-1.0, 1.0),
        ),
        left_trigger: UnitFloat::clamped(raw.left_trigger),
        right_trigger: UnitFloat::clamped(raw.right_trigger),
        buttons_mask: raw.buttons_mask,
    }
}

/// Non-blocking `gilrs` gamepad polling adapter.
pub struct GamepadAdapter {
    gilrs: Option<Gilrs>,
    snapshot: GamepadSnapshot,
}

impl GamepadAdapter {
    /// Attempts to initialize `gilrs`; degrades cleanly to an inactive adapter in headless CI.
    #[must_use]
    pub fn open() -> Self {
        let gilrs = match Gilrs::new() {
            Ok(g) => Some(g),
            Err(err) => {
                tracing::debug!(error = %err, "gilrs_unavailable_headless_fallback");
                None
            }
        };
        Self {
            gilrs,
            snapshot: GamepadSnapshot::default(),
        }
    }

    /// Polls pending `gilrs` events and returns an [`AppEvent::UpdatePeripheralRig`] when state changes.
    pub fn poll(&mut self, current_rig: &PeripheralRigState) -> Option<AppEvent> {
        let gilrs = self.gilrs.as_mut()?;
        let mut dirty = false;
        while let Some(ev) = gilrs.next_event() {
            match ev.event {
                EventType::AxisChanged(axis, val, _) => {
                    apply_axis(&mut self.snapshot, axis, val);
                    dirty = true;
                }
                EventType::ButtonPressed(btn, _) => {
                    self.snapshot.buttons_mask |= button_bit(btn);
                    dirty = true;
                }
                EventType::ButtonReleased(btn, _) => {
                    self.snapshot.buttons_mask &= !button_bit(btn);
                    dirty = true;
                }
                _ => {}
            }
        }
        if !dirty {
            return None;
        }
        let mut next = *current_rig;
        next.gamepad = self.snapshot;
        Some(AppEvent::UpdatePeripheralRig(next))
    }
}

const fn apply_axis(snap: &mut GamepadSnapshot, axis: Axis, value: f32) {
    let clamped = value.clamp(-1.0, 1.0);
    match axis {
        Axis::LeftStickX => snap.left_stick.x = clamped,
        Axis::LeftStickY => snap.left_stick.y = clamped,
        Axis::RightStickX => snap.right_stick.x = clamped,
        Axis::RightStickY => snap.right_stick.y = clamped,
        Axis::LeftZ => snap.left_trigger = UnitFloat::clamped(f32::midpoint(clamped, 1.0)),
        Axis::RightZ => snap.right_trigger = UnitFloat::clamped(f32::midpoint(clamped, 1.0)),
        _ => {}
    }
}

const fn button_bit(btn: Button) -> u32 {
    match btn {
        Button::South => 1 << 0,
        Button::East => 1 << 1,
        Button::West => 1 << 2,
        Button::North => 1 << 3,
        Button::LeftTrigger | Button::LeftTrigger2 => 1 << 4,
        Button::RightTrigger | Button::RightTrigger2 => 1 << 5,
        _ => 1 << 6,
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::{RawGamepadInput, build_gamepad_snapshot};

    #[test]
    fn clamps_gamepad_axes_and_triggers() {
        let snap = build_gamepad_snapshot(RawGamepadInput {
            left_stick: Vec2::new(2.0, -3.0),
            right_stick: Vec2::new(0.5, 0.2),
            left_trigger: -0.5,
            right_trigger: 1.8,
            buttons_mask: 5,
        });
        assert!((snap.left_stick.x - 1.0).abs() < f32::EPSILON);
        assert!((snap.left_stick.y + 1.0).abs() < f32::EPSILON);
        assert!((snap.left_trigger.get() - 0.0).abs() < f32::EPSILON);
        assert!((snap.right_trigger.get() - 1.0).abs() < f32::EPSILON);
        assert_eq!(snap.buttons_mask, 5);
    }
}
