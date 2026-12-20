//! Pure Studio input event, key, modifier, and pointer button types decoupled from `winit`.

use glam::Vec2;

/// Bitmask keyboard modifier state (`Ctrl`, `Shift`, `Alt`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StudioModifiers(u8);

impl StudioModifiers {
    /// No modifiers held.
    pub const NONE: Self = Self(0);
    /// Control modifier bit.
    pub const CTRL: Self = Self(1);
    /// Shift modifier bit.
    pub const SHIFT: Self = Self(2);
    /// Alt modifier bit.
    pub const ALT: Self = Self(4);

    /// Combines two modifier sets.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns `true` when `Ctrl` is held.
    #[must_use]
    pub const fn ctrl(self) -> bool {
        (self.0 & 1) != 0
    }

    /// Returns `true` when `Shift` is held.
    #[must_use]
    pub const fn shift(self) -> bool {
        (self.0 & 2) != 0
    }

    /// Returns `true` when `Alt` is held.
    #[must_use]
    pub const fn alt(self) -> bool {
        (self.0 & 4) != 0
    }

    /// Converts to `egui::Modifiers`.
    #[must_use]
    pub const fn to_egui(self) -> egui::Modifiers {
        egui::Modifiers {
            alt: self.alt(),
            ctrl: self.ctrl(),
            shift: self.shift(),
            mac_cmd: false,
            command: self.ctrl(),
        }
    }
}

/// Logical Studio shortcut key decoupled from `winit` for headless E2E testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioKey {
    /// `1`..`6` destination keys (paired with `Alt`).
    Digit(u8),
    /// `B` key (paired with `Ctrl` to toggle inspector).
    KeyB,
    /// `[` key (toggles inspector).
    LeftBracket,
    /// `R` key (soft spring camera reset).
    KeyR,
    /// `F1`..`F4` camera preset recall keys.
    Function(u8),
    /// `Enter` key (`Ctrl+Enter` commits staged draft; plain `Enter` activates focused widget).
    Enter,
    /// `Escape` key (discards staged draft when active).
    Escape,
    /// `Tab` key (`Tab` / `Shift+Tab` keyboard focus navigation).
    Tab,
    /// `Space` key (activates focused UI control).
    Space,
    /// `Backspace` key (edits TUI search query).
    Backspace,
}

/// Key press paired with active modifier bitmask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StudioKeyPress {
    /// Logical Studio shortcut key.
    pub key: StudioKey,
    /// Modifier bitmask.
    pub mods: StudioModifiers,
}

/// Mouse button kind decoupled from `winit` for headless E2E testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioPointerButton {
    /// Left / primary mouse button.
    Primary,
    /// Right / secondary mouse button.
    Secondary,
    /// Middle mouse button.
    Middle,
}

/// Unified Studio input event fed from either `winit` or headless E2E tests.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StudioInputEvent {
    /// Cursor moved to logical canvas coordinates `(x, y)`.
    PointerMoved(Vec2),
    /// Mouse button pressed or released.
    PointerButton {
        /// Target mouse button.
        button: StudioPointerButton,
        /// `true` on press, `false` on release.
        pressed: bool,
    },
    /// Vertical scroll wheel delta (positive = scroll up / zoom in).
    MouseWheel {
        /// Scroll lines or wheel units.
        delta_y: f32,
    },
    /// Key pressed with active modifier flags.
    KeyDown(StudioKeyPress),
    /// Printable character typed (forwarded to `egui::Event::Text` for TUI search bar).
    TextChar(char),
    /// Updated modifier state.
    ModifiersChanged(StudioModifiers),
}

/// Borrowed per-frame context for `StudioInputController::feed_event`.
pub struct InputStepCtx<'a> {
    /// Active Safe-Stream Staging store.
    pub store: &'a mut vstrem_core::BroadcastStore<vstrem_domain::AppState>,
    /// Solved `taffy` layout for Z-layer occlusion and viewport hit-testing.
    pub solved: &'a vstrem_ui_layout::SolvedLayout,
    /// `egui` raw input accumulator for the current frame.
    pub raw: &'a mut egui::RawInput,
    /// Active 3D gizmo world origin for `screen-04`, `07`, `12` (`None` on other routes).
    pub gizmo_origin: Option<glam::Vec3>,
}

/// Parameter object for [`push_egui_btn`].
#[derive(Debug, Clone, Copy)]
pub struct ButtonPush {
    /// Pointer position in logical pixels.
    pub pos: egui::Pos2,
    /// Button kind.
    pub button: StudioPointerButton,
    /// Press state (`true` on down, `false` on up).
    pub pressed: bool,
    /// Active modifiers.
    pub mods: StudioModifiers,
}

const KEY_TABLE: &[(winit::keyboard::KeyCode, StudioKey)] = {
    use winit::keyboard::KeyCode;
    &[
        (KeyCode::Digit1, StudioKey::Digit(1)),
        (KeyCode::Digit2, StudioKey::Digit(2)),
        (KeyCode::Digit3, StudioKey::Digit(3)),
        (KeyCode::Digit4, StudioKey::Digit(4)),
        (KeyCode::Digit5, StudioKey::Digit(5)),
        (KeyCode::Digit6, StudioKey::Digit(6)),
        (KeyCode::KeyB, StudioKey::KeyB),
        (KeyCode::BracketLeft, StudioKey::LeftBracket),
        (KeyCode::KeyR, StudioKey::KeyR),
        (KeyCode::F1, StudioKey::Function(1)),
        (KeyCode::F2, StudioKey::Function(2)),
        (KeyCode::F3, StudioKey::Function(3)),
        (KeyCode::F4, StudioKey::Function(4)),
        (KeyCode::Enter, StudioKey::Enter),
        (KeyCode::Escape, StudioKey::Escape),
        (KeyCode::Tab, StudioKey::Tab),
        (KeyCode::Space, StudioKey::Space),
        (KeyCode::Backspace, StudioKey::Backspace),
    ]
};

/// Maps a `winit::keyboard::PhysicalKey` to [`StudioKey`].
#[must_use]
pub fn winit_key_to_studio_key(key: winit::keyboard::PhysicalKey) -> Option<StudioKey> {
    let winit::keyboard::PhysicalKey::Code(code) = key else {
        return None;
    };
    KEY_TABLE.iter().find(|(k, _)| *k == code).map(|(_, s)| *s)
}

/// Appends a Backspace key event to `raw` (for TUI search bar editing).
pub fn push_egui_backspace(raw: &mut egui::RawInput, mods: StudioModifiers) {
    raw.events.push(egui::Event::Key {
        key: egui::Key::Backspace,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: mods.to_egui(),
    });
}

/// Appends an `egui::Event::PointerButton` to `raw`.
pub fn push_egui_btn(raw: &mut egui::RawInput, push: ButtonPush) {
    let btn = match push.button {
        StudioPointerButton::Primary => egui::PointerButton::Primary,
        StudioPointerButton::Secondary => egui::PointerButton::Secondary,
        StudioPointerButton::Middle => egui::PointerButton::Middle,
    };
    raw.events.push(egui::Event::PointerButton {
        pos: push.pos,
        button: btn,
        pressed: push.pressed,
        modifiers: push.mods.to_egui(),
    });
}

#[cfg(test)]
mod tests {
    use winit::keyboard::{KeyCode, PhysicalKey};

    use super::{StudioKey, StudioModifiers, winit_key_to_studio_key};

    #[test]
    fn maps_modifiers_and_winit_physical_keys() {
        let mods = StudioModifiers::CTRL.union(StudioModifiers::ALT);
        assert!(mods.ctrl() && mods.alt() && !mods.shift());
        assert!(mods.to_egui().ctrl && mods.to_egui().alt);
        assert_eq!(
            winit_key_to_studio_key(PhysicalKey::Code(KeyCode::Digit2)),
            Some(StudioKey::Digit(2))
        );
        assert_eq!(
            winit_key_to_studio_key(PhysicalKey::Code(KeyCode::F4)),
            Some(StudioKey::Function(4))
        );
        assert_eq!(
            winit_key_to_studio_key(PhysicalKey::Code(KeyCode::KeyZ)),
            None
        );
    }
}
