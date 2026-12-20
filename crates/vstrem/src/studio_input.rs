//! Unified Studio mouse/keyboard input controller with Z-layer occlusion and VR hysteresis.

use egui::Pos2;
use glam::Vec2;
use vstrem_adapters::ui_painter::is_occluded_by_chrome;
use vstrem_core::{BroadcastStore, dispatch_event, pointer};
use vstrem_domain::{AppEffect, AppEvent, AppState, CameraPresetSlot, PointerState};

use crate::studio_gizmo_drag::GizmoDragState;
use crate::studio_input_keys::handle_studio_key;
use crate::studio_input_types::{ButtonPush, push_egui_backspace, push_egui_btn};
pub use crate::studio_input_types::{
    InputStepCtx, StudioInputEvent, StudioKey, StudioKeyPress, StudioModifiers,
    StudioPointerButton, winit_key_to_studio_key,
};
use crate::studio_input_viewport::{
    ViewportDragState, ViewportPress, WheelInput, is_inside_stage_viewport, preset_slot_at,
    route_studio_wheel,
};

const LONG_PRESS_SAVE_MS: u32 = 600;

/// Stateful Studio mouse & keyboard controller enforcing Z-layer occlusion and VR hysteresis.
#[derive(Default)]
pub struct StudioInputController {
    pointer: PointerState,
    primary_down: bool,
    has_pos: bool,
    mods: StudioModifiers,
    drag: ViewportDragState,
    gizmo_drag: GizmoDragState,
    clock_ms: u64,
    long_press_preset: Option<(CameraPresetSlot, u32)>,
    focus_idx: Option<usize>,
}

impl StudioInputController {
    /// Creates a new resting [`StudioInputController`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances deterministic timers (`clock_ms`, VR long-press `600ms` camera preset save).
    pub fn advance_time(
        &mut self,
        store: &mut BroadcastStore<AppState>,
        dt_ms: u32,
    ) -> Vec<AppEffect> {
        self.clock_ms = self.clock_ms.saturating_add(u64::from(dt_ms));
        self.pointer.mode = store.live().pointer.mode;
        pointer::tick(&mut self.pointer, dt_ms);
        if let Some((slot, elapsed)) = self.long_press_preset {
            let next = elapsed.saturating_add(dt_ms);
            if next >= LONG_PRESS_SAVE_MS {
                self.long_press_preset = None;
                return dispatch_event(store, AppEvent::SaveCameraPreset(slot))
                    .into_iter()
                    .collect();
            }
            self.long_press_preset = Some((slot, next));
        }
        Vec::new()
    }

    /// Routes one [`StudioInputEvent`] through VR hysteresis, Z-layer occlusion, and shortcuts.
    pub fn feed_event(
        &mut self,
        ctx: &mut InputStepCtx<'_>,
        ev: StudioInputEvent,
    ) -> Vec<AppEffect> {
        let live_state = ctx.store.live();
        self.pointer.mode = live_state.pointer.mode;
        match ev {
            StudioInputEvent::ModifiersChanged(m) => {
                self.mods = m;
                Vec::new()
            }
            StudioInputEvent::KeyDown(press) => {
                self.mods = press.mods;
                if press.key == StudioKey::Backspace {
                    push_egui_backspace(ctx.raw, press.mods);
                    return Vec::new();
                }
                handle_studio_key(ctx.store, ctx.solved, &mut self.focus_idx, press)
            }
            StudioInputEvent::TextChar(ch) => {
                ctx.raw.events.push(egui::Event::Text(ch.to_string()));
                Vec::new()
            }
            StudioInputEvent::PointerMoved(pos) => self.on_move(ctx, pos),
            StudioInputEvent::PointerButton { button, pressed } => {
                self.on_button(ctx, button, pressed)
            }
            StudioInputEvent::MouseWheel { delta_y } => {
                let stab = self.pointer.stabilized_position_dp;
                route_studio_wheel(
                    ctx.store,
                    ctx.solved,
                    ctx.raw,
                    WheelInput {
                        pos: Pos2::new(stab.x, stab.y),
                        delta_y,
                        mods: self.mods,
                    },
                )
            }
        }
    }

    fn on_move(&mut self, ctx: &mut InputStepCtx<'_>, pos: Vec2) -> Vec<AppEffect> {
        if self.has_pos {
            pointer::apply_input(&mut self.pointer, pos, self.primary_down);
        } else {
            self.pointer.raw_position_dp = pos;
            self.pointer.stabilized_position_dp = pos;
            self.has_pos = true;
        }
        let stab = self.pointer.stabilized_position_dp;
        ctx.raw
            .events
            .push(egui::Event::PointerMoved(Pos2::new(stab.x, stab.y)));
        if self.gizmo_drag.is_active() {
            return self.gizmo_drag.step_drag(ctx.store, ctx.solved, stab);
        }
        self.drag.step_drag(ctx.store, stab)
    }

    fn on_button(
        &mut self,
        ctx: &mut InputStepCtx<'_>,
        button: StudioPointerButton,
        pressed: bool,
    ) -> Vec<AppEffect> {
        if button == StudioPointerButton::Primary {
            self.primary_down = pressed;
            let raw_pos = self.pointer.raw_position_dp;
            if pressed && self.has_pos {
                self.pointer.stabilized_position_dp = raw_pos;
                ctx.raw
                    .events
                    .push(egui::Event::PointerMoved(Pos2::new(raw_pos.x, raw_pos.y)));
            }
            pointer::apply_input(&mut self.pointer, raw_pos, pressed);
        }
        let stab = self.pointer.stabilized_position_dp;
        let pos = Pos2::new(stab.x, stab.y);
        if !pressed {
            self.long_press_preset = None;
            let ended_gizmo = self.gizmo_drag.end();
            let ended_cam = self.drag.end();
            if !ended_gizmo && !ended_cam {
                let b = ButtonPush {
                    pos,
                    button,
                    pressed: false,
                    mods: self.mods,
                };
                push_egui_btn(ctx.raw, b);
            }
            return Vec::new();
        }
        self.on_press_down(ctx, button, stab)
    }

    fn on_press_down(
        &mut self,
        ctx: &mut InputStepCtx<'_>,
        button: StudioPointerButton,
        stab: Vec2,
    ) -> Vec<AppEffect> {
        let pos = Pos2::new(stab.x, stab.y);
        let b = ButtonPush {
            pos,
            button,
            pressed: true,
            mods: self.mods,
        };
        if is_occluded_by_chrome(ctx.solved, pos, Pos2::ZERO) {
            self.long_press_preset = (button == StudioPointerButton::Primary)
                .then(|| preset_slot_at(ctx.solved, pos))
                .flatten()
                .map(|s| (s, 0));
            push_egui_btn(ctx.raw, b);
            return Vec::new();
        }
        if is_inside_stage_viewport(ctx.solved, pos) {
            if button == StudioPointerButton::Primary
                && !self.mods.shift()
                && self.gizmo_drag.try_begin(ctx, stab)
            {
                return Vec::new();
            }
            let press = ViewportPress {
                button,
                mods: self.mods,
                pos: stab,
                clock_ms: self.clock_ms,
            };
            return self.drag.begin(ctx.store, press);
        }
        push_egui_btn(ctx.raw, b);
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppState, PointerDensityMode};
    use vstrem_ui_layout::SolvedLayout;

    use super::{InputStepCtx, StudioInputController, StudioInputEvent, StudioPointerButton};

    #[test]
    fn vr_hysteresis_absorbs_5px_tremor_during_press() {
        let mut store = BroadcastStore::new(AppState::default());
        drop(store.apply_edit(|s| s.pointer.mode = PointerDensityMode::Vr));
        let solved = SolvedLayout {
            root_size: (1600.0, 1000.0),
            controls: Vec::new(),
            surfaces: Vec::new(),
            anatomy: std::collections::BTreeMap::new(),
        };
        let mut ctrl = StudioInputController::new();
        let mut raw = egui::RawInput::default();
        let mut ctx = InputStepCtx {
            store: &mut store,
            solved: &solved,
            raw: &mut raw,
            gizmo_origin: None,
        };
        for ev in [
            StudioInputEvent::PointerMoved(Vec2::new(100.0, 100.0)),
            StudioInputEvent::PointerButton {
                button: StudioPointerButton::Primary,
                pressed: true,
            },
            StudioInputEvent::PointerMoved(Vec2::new(105.0, 96.0)),
        ] {
            drop(ctrl.feed_event(&mut ctx, ev));
        }
        assert_eq!(ctrl.pointer.stabilized_position_dp, Vec2::new(100.0, 100.0));
    }
}
