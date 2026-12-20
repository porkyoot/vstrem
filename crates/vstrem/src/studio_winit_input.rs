//! `winit` event translation helpers for [`super::studio_window`] and [`super::studio_input`].

use glam::Vec2;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};

use crate::studio_input_types::{
    StudioInputEvent, StudioKeyPress, StudioModifiers, StudioPointerButton, winit_key_to_studio_key,
};

/// Translates a `winit::event::WindowEvent` into a [`StudioInputEvent`], updating `mods`.
pub fn translate_window_input(
    mods: &mut StudioModifiers,
    event: &WindowEvent,
) -> Option<StudioInputEvent> {
    match event {
        WindowEvent::ModifiersChanged(m) => {
            *mods = winit_mods_to_studio(m.state());
            Some(StudioInputEvent::ModifiersChanged(*mods))
        }
        WindowEvent::CursorMoved { position, .. } => {
            Some(StudioInputEvent::PointerMoved(Vec2::new(
                vstrem_tokens::f64_to_f32(position.x),
                vstrem_tokens::f64_to_f32(position.y),
            )))
        }
        WindowEvent::MouseInput { state, button, .. } => {
            winit_button_to_studio(*button).map(|btn| StudioInputEvent::PointerButton {
                button: btn,
                pressed: *state == ElementState::Pressed,
            })
        }
        WindowEvent::MouseWheel { delta, .. } => Some(StudioInputEvent::MouseWheel {
            delta_y: match delta {
                MouseScrollDelta::LineDelta(_, y) => *y,
                MouseScrollDelta::PixelDelta(pos) => vstrem_tokens::f64_to_f32(pos.y) * 0.02,
            },
        }),
        WindowEvent::KeyboardInput { event, .. }
            if event.state == ElementState::Pressed && !event.repeat =>
        {
            translate_key_input(*mods, event)
        }
        _ => None,
    }
}

fn translate_key_input(
    mods: StudioModifiers,
    event: &winit::event::KeyEvent,
) -> Option<StudioInputEvent> {
    use crate::studio_input_types::StudioKey;
    let mapped = winit_key_to_studio_key(event.physical_key);
    let priority = mapped.is_some_and(|k| {
        mods.ctrl()
            || mods.alt()
            || matches!(
                k,
                StudioKey::Backspace
                    | StudioKey::Escape
                    | StudioKey::Enter
                    | StudioKey::Tab
                    | StudioKey::Function(_)
            )
    });
    if priority {
        return mapped.map(|key| StudioInputEvent::KeyDown(StudioKeyPress { key, mods }));
    }
    if !mods.ctrl()
        && !mods.alt()
        && let Some(txt) = &event.text
        && let Some(ch) = txt.chars().next()
        && !ch.is_control()
    {
        return Some(StudioInputEvent::TextChar(ch));
    }
    mapped.map(|key| StudioInputEvent::KeyDown(StudioKeyPress { key, mods }))
}

fn winit_mods_to_studio(state: winit::keyboard::ModifiersState) -> StudioModifiers {
    let mut m = StudioModifiers::NONE;
    if state.control_key() {
        m = m.union(StudioModifiers::CTRL);
    }
    if state.shift_key() {
        m = m.union(StudioModifiers::SHIFT);
    }
    if state.alt_key() {
        m = m.union(StudioModifiers::ALT);
    }
    m
}

const fn winit_button_to_studio(btn: MouseButton) -> Option<StudioPointerButton> {
    match btn {
        MouseButton::Left => Some(StudioPointerButton::Primary),
        MouseButton::Right => Some(StudioPointerButton::Secondary),
        MouseButton::Middle => Some(StudioPointerButton::Middle),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use winit::event::MouseButton;

    use super::winit_button_to_studio;
    use crate::studio_input_types::StudioPointerButton;

    #[test]
    fn maps_mouse_buttons_cleanly() {
        assert_eq!(
            winit_button_to_studio(MouseButton::Left),
            Some(StudioPointerButton::Primary)
        );
        assert_eq!(
            winit_button_to_studio(MouseButton::Right),
            Some(StudioPointerButton::Secondary)
        );
        assert_eq!(
            winit_button_to_studio(MouseButton::Middle),
            Some(StudioPointerButton::Middle)
        );
    }
}
