//! Attached 3D props and autonomous Stage FX alerts with deterministic TTL.

use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use vstrem_tokens::LabColor;

/// Anchor slot for bone-attached 3D props.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PropSlot {
    /// Head / crown anchor (hats, glasses, ears).
    Head,
    /// Left hand anchor.
    LeftHand,
    /// Right hand anchor.
    RightHand,
    /// Back / spine anchor (wings, cape, backpack).
    Back,
    /// World-space desk anchor (microphone, controller, mug).
    Desk,
}

const fn default_prop_scale() -> f32 {
    1.0
}

/// A single 3D prop attached to an avatar bone or desk slot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttachedProp {
    /// Unique prop identifier.
    pub id: String,
    /// Target anchor slot.
    pub slot: PropSlot,
    /// Local translation offset relative to the anchor bone.
    pub local_offset: Vec3,
    /// Local orientation relative to the anchor bone.
    pub local_rotation: Quat,
    /// Uniform scale factor (`0.1..=4.0`, default `1.0`).
    #[serde(default = "default_prop_scale")]
    pub scale: f32,
    /// Whether the prop is currently rendered.
    pub visible: bool,
}

use super::studio_modes::PropGizmoMode;

fn default_selected_prop_id() -> String {
    "glasses".to_owned()
}

/// Collection of all bone-attached props keyed deterministically by ID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttachedPropState {
    /// Attached props indexed by unique identifier.
    pub props: BTreeMap<String, AttachedProp>,
    /// Active prop ID inspected/edited on `screen-12`.
    #[serde(default = "default_selected_prop_id")]
    pub selected_prop_id: String,
    /// Active 3D gizmo manipulation mode on `screen-12` (`6214`).
    #[serde(default)]
    pub gizmo_mode: PropGizmoMode,
    /// Whether secondary bone-follow lag is enabled on `screen-12` (`6213`).
    #[serde(default)]
    pub physics_lag: bool,
}

impl Default for AttachedPropState {
    fn default() -> Self {
        Self {
            props: BTreeMap::new(),
            selected_prop_id: default_selected_prop_id(),
            gizmo_mode: PropGizmoMode::Move,
            physics_lag: false,
        }
    }
}

impl AttachedPropState {
    /// Returns `true` when prop `id` exists and is currently visible.
    #[must_use]
    pub fn is_visible(&self, id: &str) -> bool {
        self.props.get(id).is_some_and(|p| p.visible)
    }

    /// Returns the currently selected prop on `screen-12` (or first entry if `selected_prop_id` is absent).
    #[must_use]
    pub fn active_prop(&self) -> Option<&AttachedProp> {
        self.props
            .get(&self.selected_prop_id)
            .or_else(|| self.props.values().next())
    }
}

/// Kind of autonomous visual Stage FX alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StageFxKind {
    /// Confetti burst particles.
    Confetti,
    /// Floating 2D/3D emote sprites.
    FloatingEmote,
    /// Sweeping stage spotlight cone.
    SpotlightSweep,
    /// Ambient sparkle particles.
    Sparkles,
    /// Autonomous animated stage prop with TTL.
    AnimatedProp,
}

/// Live autonomous particle or animated stage prop instance.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StageFxInstance {
    /// Monotonic deterministic instance identifier.
    pub id: u64,
    /// Visual effect category.
    pub kind: StageFxKind,
    /// Current world-space position in meters.
    pub position: Vec3,
    /// Current world-space linear velocity in meters/second.
    pub velocity: Vec3,
    /// Effect tint in CIELAB `L*a*b*`.
    pub tint: LabColor,
    /// Remaining time-to-live in milliseconds (`0` = expired).
    pub ttl_ms: u32,
}

/// Autonomous Stage FX alert manager state with strict entity budget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageFxState {
    /// Currently active Stage FX instances.
    pub active: Vec<StageFxInstance>,
    /// Maximum simultaneous entities permitted (budget cap).
    pub max_entities: u16,
    /// Next monotonic instance ID.
    pub next_id: u64,
    /// Fractional spawn accumulator for `ContinuousLoop` synthesizer emission (`screen-13`).
    #[serde(default)]
    pub emit_accumulator: f32,
}

impl Default for StageFxState {
    fn default() -> Self {
        Self {
            active: Vec::new(),
            max_entities: 64,
            next_id: 1,
            emit_accumulator: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AttachedPropState, StageFxState, default_prop_scale};

    #[test]
    fn default_props_and_stage_fx_have_bounded_budget() {
        let props = AttachedPropState::default();
        assert!(props.props.is_empty());
        assert!((default_prop_scale() - 1.0).abs() < f32::EPSILON);

        let fx = StageFxState::default();
        assert_eq!(fx.active.len(), 0);
        assert_eq!(fx.max_entities, 64);
        assert_eq!(fx.next_id, 1);

        assert_eq!(props.selected_prop_id, "glasses");
        assert!(!props.is_visible("glasses"));
        assert!(props.active_prop().is_none());
        let mut p = AttachedPropState::default();
        p.props.insert(
            "glasses".to_owned(),
            super::AttachedProp {
                id: "glasses".to_owned(),
                slot: super::PropSlot::Head,
                local_offset: glam::Vec3::ZERO,
                local_rotation: glam::Quat::IDENTITY,
                scale: 1.0,
                visible: true,
            },
        );
        assert!(p.is_visible("glasses"));
        assert_eq!(p.active_prop().map(|a| a.id.as_str()), Some("glasses"));
    }
}
