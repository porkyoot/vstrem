//! Complete catalog of all 52 standard `ARKit` facial blendshapes.

use serde::{Deserialize, Serialize};

/// Complete catalog of all 52 standard `ARKit` facial blendshape coefficients.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ArkitBlendshape {
    /// Left eyelid closure.
    EyeBlinkLeft,
    /// Left eye looking downward.
    EyeLookDownLeft,
    /// Left eye looking inward toward the nose.
    EyeLookInLeft,
    /// Left eye looking outward.
    EyeLookOutLeft,
    /// Left eye looking upward.
    EyeLookUpLeft,
    /// Left eye squinting.
    EyeSquintLeft,
    /// Left eye widening.
    EyeWideLeft,
    /// Right eyelid closure.
    EyeBlinkRight,
    /// Right eye looking downward.
    EyeLookDownRight,
    /// Right eye looking inward toward the nose.
    EyeLookInRight,
    /// Right eye looking outward.
    EyeLookOutRight,
    /// Right eye looking upward.
    EyeLookUpRight,
    /// Right eye squinting.
    EyeSquintRight,
    /// Right eye widening.
    EyeWideRight,
    /// Jaw thrust forward.
    JawForward,
    /// Jaw shifted left.
    JawLeft,
    /// Jaw shifted right.
    JawRight,
    /// Jaw opening downward.
    JawOpen,
    /// Lips pressed closed independently of jaw.
    MouthClose,
    /// Lips funneled outward.
    MouthFunnel,
    /// Lips puckered forward.
    MouthPucker,
    /// Mouth shifted left.
    MouthLeft,
    /// Mouth shifted right.
    MouthRight,
    /// Left mouth corner raised in a smile.
    MouthSmileLeft,
    /// Right mouth corner raised in a smile.
    MouthSmileRight,
    /// Left mouth corner pulled down in a frown.
    MouthFrownLeft,
    /// Right mouth corner pulled down in a frown.
    MouthFrownRight,
    /// Left cheek dimple pulled backward.
    MouthDimpleLeft,
    /// Right cheek dimple pulled backward.
    MouthDimpleRight,
    /// Left mouth corner stretched outward.
    MouthStretchLeft,
    /// Right mouth corner stretched outward.
    MouthStretchRight,
    /// Lower lip rolled inward.
    MouthRollLower,
    /// Upper lip rolled inward.
    MouthRollUpper,
    /// Lower lip pushed upward.
    MouthShrugLower,
    /// Upper lip pushed upward.
    MouthShrugUpper,
    /// Left lip side pressed together.
    MouthPressLeft,
    /// Right lip side pressed together.
    MouthPressRight,
    /// Left lower lip pulled downward.
    MouthLowerDownLeft,
    /// Right lower lip pulled downward.
    MouthLowerDownRight,
    /// Left upper lip pulled upward.
    MouthUpperUpLeft,
    /// Right upper lip pulled upward.
    MouthUpperUpRight,
    /// Left eyebrow lowered.
    BrowDownLeft,
    /// Right eyebrow lowered.
    BrowDownRight,
    /// Inner eyebrows raised upward.
    BrowInnerUp,
    /// Left outer eyebrow raised upward.
    BrowOuterUpLeft,
    /// Right outer eyebrow raised upward.
    BrowOuterUpRight,
    /// Both cheeks puffed outward.
    CheekPuff,
    /// Left cheek raised in a squint.
    CheekSquintLeft,
    /// Right cheek raised in a squint.
    CheekSquintRight,
    /// Left nostril raised in a sneer.
    NoseSneerLeft,
    /// Right nostril raised in a sneer.
    NoseSneerRight,
    /// Tongue extended outward.
    TongueOut,
}

impl ArkitBlendshape {
    /// All 52 `ARKit` blendshapes in canonical specification order.
    pub const ALL: [Self; 52] = [
        Self::EyeBlinkLeft,
        Self::EyeLookDownLeft,
        Self::EyeLookInLeft,
        Self::EyeLookOutLeft,
        Self::EyeLookUpLeft,
        Self::EyeSquintLeft,
        Self::EyeWideLeft,
        Self::EyeBlinkRight,
        Self::EyeLookDownRight,
        Self::EyeLookInRight,
        Self::EyeLookOutRight,
        Self::EyeLookUpRight,
        Self::EyeSquintRight,
        Self::EyeWideRight,
        Self::JawForward,
        Self::JawLeft,
        Self::JawRight,
        Self::JawOpen,
        Self::MouthClose,
        Self::MouthFunnel,
        Self::MouthPucker,
        Self::MouthLeft,
        Self::MouthRight,
        Self::MouthSmileLeft,
        Self::MouthSmileRight,
        Self::MouthFrownLeft,
        Self::MouthFrownRight,
        Self::MouthDimpleLeft,
        Self::MouthDimpleRight,
        Self::MouthStretchLeft,
        Self::MouthStretchRight,
        Self::MouthRollLower,
        Self::MouthRollUpper,
        Self::MouthShrugLower,
        Self::MouthShrugUpper,
        Self::MouthPressLeft,
        Self::MouthPressRight,
        Self::MouthLowerDownLeft,
        Self::MouthLowerDownRight,
        Self::MouthUpperUpLeft,
        Self::MouthUpperUpRight,
        Self::BrowDownLeft,
        Self::BrowDownRight,
        Self::BrowInnerUp,
        Self::BrowOuterUpLeft,
        Self::BrowOuterUpRight,
        Self::CheekPuff,
        Self::CheekSquintLeft,
        Self::CheekSquintRight,
        Self::NoseSneerLeft,
        Self::NoseSneerRight,
        Self::TongueOut,
    ];
}
