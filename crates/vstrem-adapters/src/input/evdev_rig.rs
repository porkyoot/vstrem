//! Anonymized keyboard and mouse zone adapter using `evdev` (zero keylogging).

use evdev::{Device, EventSummary, KeyCode, RelativeAxisCode};
use glam::Vec2;
use vstrem_domain::{AppEvent, KeyboardZone, MouseZone, PeripheralRigState};

/// Pure privacy-preserving mapper converting a Linux `evdev` key code into a coarse
/// [`KeyboardZone`] (never records individual keys or text).
#[must_use]
pub const fn classify_key_code(code: u16) -> Option<KeyboardZone> {
    match code {
        59..=68 | 87 | 88 => Some(KeyboardZone::FunctionRow),
        57 => Some(KeyboardZone::Spacebar),
        1..=6 | 15..=20 | 29..=34 | 42..=47 | 56 | 58 => Some(KeyboardZone::LeftCluster),
        7..=14 | 21..=25 | 35..=38 | 48..=50 => Some(KeyboardZone::CenterCluster),
        26..=28 | 39..=41 | 51..=55 | 71..=83 | 96..=108 => Some(KeyboardZone::RightCluster),
        _ => None,
    }
}

/// Pure mapper converting an `evdev` mouse button key code into an anonymized [`MouseZone`].
#[must_use]
pub const fn classify_mouse_button(key: KeyCode) -> Option<MouseZone> {
    match key {
        KeyCode::BTN_LEFT => Some(MouseZone::LeftClick),
        KeyCode::BTN_RIGHT => Some(MouseZone::RightClick),
        _ => None,
    }
}

/// Non-blocking `evdev` adapter emitting anonymized keyboard/mouse zone activity.
pub struct EvdevZoneAdapter {
    devices: Vec<Device>,
}

impl EvdevZoneAdapter {
    /// Discovers readable `evdev` input devices in non-blocking mode; returns empty adapter
    /// without failing if `/dev/input` is inaccessible (e.g. sandbox/CI).
    #[must_use]
    pub fn open() -> Self {
        let mut devices = Vec::new();
        for (_, dev) in evdev::enumerate() {
            if dev.set_nonblocking(true).is_ok() {
                devices.push(dev);
            }
        }
        Self { devices }
    }

    /// Polls all attached `evdev` devices and returns an anonymized [`AppEvent::UpdatePeripheralRig`]
    /// if any coarse zone changed.
    pub fn poll(&mut self, current_rig: &PeripheralRigState) -> Option<AppEvent> {
        let mut next = *current_rig;
        let mut dirty = false;
        for dev in &mut self.devices {
            let Ok(events) = dev.fetch_events() else {
                continue;
            };
            for ev in events {
                if apply_evdev_summary(&ev.destructure(), &mut next) {
                    dirty = true;
                }
            }
        }
        dirty.then_some(AppEvent::UpdatePeripheralRig(next))
    }
}

fn apply_evdev_summary(summary: &EventSummary, rig: &mut PeripheralRigState) -> bool {
    match *summary {
        EventSummary::Key(_, key, value) => {
            if let Some(mzone) = classify_mouse_button(key) {
                rig.mouse_zone = if value > 0 { mzone } else { MouseZone::Idle };
                return true;
            }
            if let Some(kzone) = classify_key_code(key.code()) {
                rig.active_keyboard_zone = (value > 0).then_some(kzone);
                return true;
            }
            false
        }
        EventSummary::RelativeAxis(_, axis, delta) => match axis {
            RelativeAxisCode::REL_X => {
                let d = f32::from(i16::try_from(delta).unwrap_or(0)) * 0.005;
                rig.mouse_position = Vec2::new(
                    (rig.mouse_position.x + d).clamp(-1.0, 1.0),
                    rig.mouse_position.y,
                );
                rig.mouse_zone = MouseZone::Moving;
                true
            }
            RelativeAxisCode::REL_Y => {
                let d = f32::from(i16::try_from(delta).unwrap_or(0)) * 0.005;
                rig.mouse_position = Vec2::new(
                    rig.mouse_position.x,
                    (rig.mouse_position.y + d).clamp(-1.0, 1.0),
                );
                rig.mouse_zone = MouseZone::Moving;
                true
            }
            RelativeAxisCode::REL_WHEEL => {
                rig.mouse_zone = MouseZone::Scroll;
                true
            }
            _ => false,
        },
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use evdev::KeyCode;
    use vstrem_domain::{KeyboardZone, MouseZone};

    use super::{classify_key_code, classify_mouse_button};

    #[test]
    fn classifies_keyboard_and_mouse_zones_anonymously() {
        assert_eq!(classify_key_code(17), Some(KeyboardZone::LeftCluster)); // W
        assert_eq!(classify_key_code(57), Some(KeyboardZone::Spacebar));
        assert_eq!(classify_key_code(59), Some(KeyboardZone::FunctionRow)); // F1
        assert_eq!(classify_key_code(28), Some(KeyboardZone::RightCluster)); // Enter
        assert_eq!(
            classify_mouse_button(KeyCode::BTN_LEFT),
            Some(MouseZone::LeftClick)
        );
        assert_eq!(
            classify_mouse_button(KeyCode::BTN_RIGHT),
            Some(MouseZone::RightClick)
        );
    }
}
