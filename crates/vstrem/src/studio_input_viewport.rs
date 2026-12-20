//! 3D `StageViewport` camera drag, wheel zoom, and double-click reset state machine.

use std::f32::consts::PI;

use egui::Pos2;
use glam::Vec2;
use vstrem_adapters::ui_painter::is_occluded_by_chrome;
use vstrem_core::{BroadcastStore, dispatch_event};
use vstrem_domain::{AppEffect, AppEvent, AppState};
use vstrem_ui_layout::SolvedLayout;

use crate::studio_input_types::{StudioModifiers, StudioPointerButton};

const ORBIT_RAD_PER_PX: f32 = PI / 360.0;
const PAN_M_PER_PX: f32 = 0.003;
const ZOOM_M_PER_WHEEL: f32 = 0.25;
const DOUBLE_CLICK_MS: u64 = 350;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum ViewportDragMode {
    #[default]
    None,
    Orbit,
    Pan,
}

/// Parameters for [`ViewportDragState::begin`].
#[derive(Debug, Clone, Copy)]
pub struct ViewportPress {
    pub button: StudioPointerButton,
    pub mods: StudioModifiers,
    pub pos: Vec2,
    pub clock_ms: u64,
}

/// Manages 3D viewport orbit/pan drags and double-click spring camera reset.
#[derive(Default)]
pub struct ViewportDragState {
    mode: ViewportDragMode,
    last_pos: Option<Vec2>,
    last_click_ms: Option<u64>,
}

impl ViewportDragState {
    /// Creates an idle [`ViewportDragState`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            mode: ViewportDragMode::None,
            last_pos: None,
            last_click_ms: None,
        }
    }

    /// Returns `true` when an orbit or pan drag is active.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        !matches!(self.mode, ViewportDragMode::None)
    }

    /// Ends any active drag and returns whether one was active.
    pub const fn end(&mut self) -> bool {
        let was_active = self.is_active();
        self.mode = ViewportDragMode::None;
        self.last_pos = None;
        was_active
    }

    /// Begins a viewport orbit/pan drag or triggers double-click camera reset.
    pub fn begin(
        &mut self,
        store: &mut BroadcastStore<AppState>,
        press: ViewportPress,
    ) -> Vec<AppEffect> {
        if press.button == StudioPointerButton::Primary && !press.mods.shift() {
            if let Some(prev_ms) = self.last_click_ms
                && press.clock_ms.saturating_sub(prev_ms) <= DOUBLE_CLICK_MS
            {
                self.last_click_ms = None;
                return dispatch_event(store, AppEvent::ResetCamera)
                    .into_iter()
                    .collect();
            }
            self.last_click_ms = Some(press.clock_ms);
            self.mode = ViewportDragMode::Orbit;
        } else {
            self.mode = ViewportDragMode::Pan;
        }
        self.last_pos = Some(press.pos);
        Vec::new()
    }

    /// Advances an active orbit/pan drag with a new stabilized pointer position.
    pub fn step_drag(
        &mut self,
        store: &mut BroadcastStore<AppState>,
        stab: Vec2,
    ) -> Vec<AppEffect> {
        let Some(prev) = self
            .is_active()
            .then(|| self.last_pos.replace(stab))
            .flatten()
        else {
            return Vec::new();
        };
        let d = stab - prev;
        if d.length_squared() > 1.0 {
            self.last_click_ms = None;
        }
        let ev = match self.mode {
            ViewportDragMode::Orbit => AppEvent::CameraOrbit {
                delta_yaw: d.x * ORBIT_RAD_PER_PX,
                delta_pitch: d.y * ORBIT_RAD_PER_PX,
            },
            ViewportDragMode::Pan => AppEvent::CameraPan {
                delta_x: -d.x * PAN_M_PER_PX,
                delta_y: d.y * PAN_M_PER_PX,
            },
            ViewportDragMode::None => return Vec::new(),
        };
        dispatch_event(store, ev).into_iter().collect()
    }
}

/// Scroll-wheel parameters for [`route_studio_wheel`].
#[derive(Debug, Clone, Copy)]
pub struct WheelInput {
    pub pos: Pos2,
    pub delta_y: f32,
    pub mods: StudioModifiers,
}

/// Routes a scroll-wheel event to `egui` Chrome (when occluded) or to 3D stage camera zoom.
pub fn route_studio_wheel(
    store: &mut BroadcastStore<AppState>,
    solved: &SolvedLayout,
    raw: &mut egui::RawInput,
    wheel: WheelInput,
) -> Vec<AppEffect> {
    if !wheel.delta_y.is_finite() {
        return Vec::new();
    }
    if is_occluded_by_chrome(solved, wheel.pos, Pos2::ZERO) {
        raw.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::Vec2::new(0.0, wheel.delta_y),
            modifiers: wheel.mods.to_egui(),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        });
        return Vec::new();
    }
    if is_inside_stage_viewport(solved, wheel.pos) {
        return dispatch_event(
            store,
            AppEvent::CameraZoom(-wheel.delta_y * ZOOM_M_PER_WHEEL),
        )
        .into_iter()
        .collect();
    }
    Vec::new()
}

/// Returns `true` if `pos` is inside `StageViewportSlot` (`WidgetId(5011)`).
#[must_use]
pub fn is_inside_stage_viewport(solved: &SolvedLayout, pos: Pos2) -> bool {
    solved.controls.iter().any(|c| {
        c.id.0 == 5011
            && egui::Rect::from_min_size(Pos2::new(c.x, c.y), egui::Vec2::new(c.width, c.height))
                .contains(pos)
    })
}

/// Returns the camera preset slot (`Slot1..=Slot4`) if `pos` hits a preset chip (`5102..=5105`).
#[must_use]
pub fn preset_slot_at(solved: &SolvedLayout, pos: Pos2) -> Option<vstrem_domain::CameraPresetSlot> {
    use vstrem_domain::CameraPresetSlot;
    let mapping = [
        (5102_u64, CameraPresetSlot::Slot1),
        (5103_u64, CameraPresetSlot::Slot2),
        (5104_u64, CameraPresetSlot::Slot3),
        (5105_u64, CameraPresetSlot::Slot4),
    ];
    solved.controls.iter().find_map(|c| {
        let (_, slot) = mapping.iter().find(|(id, _)| *id == c.id.0)?;
        let r = egui::Rect::from_min_size(Pos2::new(c.x, c.y), egui::Vec2::new(c.width, c.height));
        r.contains(pos).then_some(*slot)
    })
}

#[cfg(test)]
mod tests {
    use glam::Vec2;
    use vstrem_core::BroadcastStore;
    use vstrem_domain::AppState;

    use super::{ViewportDragState, ViewportPress};
    use crate::studio_input_types::{StudioModifiers, StudioPointerButton};

    #[test]
    fn orbit_drag_cancels_double_click_and_moves_yaw() {
        let mut store = BroadcastStore::new(AppState::default());
        let mut drag = ViewportDragState::new();
        drop(drag.begin(
            &mut store,
            ViewportPress {
                button: StudioPointerButton::Primary,
                mods: StudioModifiers::NONE,
                pos: Vec2::new(500.0, 500.0),
                clock_ms: 100,
            },
        ));
        drop(drag.step_drag(&mut store, Vec2::new(680.0, 500.0)));
        assert!((store.live().camera.yaw_rad - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
        assert!(drag.end());
    }
}
