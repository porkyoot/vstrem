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

/// Collection of all bone-attached props keyed deterministically by ID.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AttachedPropState {
    /// Attached props indexed by unique identifier.
    pub props: BTreeMap<String, AttachedProp>,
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
}

impl Default for StageFxState {
    fn default() -> Self {
        Self {
            active: Vec::new(),
            max_entities: 64,
            next_id: 1,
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
    }
}
