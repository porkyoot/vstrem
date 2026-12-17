//! Declarative 1:1 `VRCFaceTracking` v2 -> `ARKit` 52 lookup table.

use vstrem_domain::{ArkitBlendshape, VrcftParam};

/// Direct 1:1 mapping from scalar `[0.0, 1.0]` VRCFT v2 parameters to `ARKit` blendshapes.
pub(super) const DIRECT_ARKIT_MAP: &[(VrcftParam, ArkitBlendshape)] = &[
    (VrcftParam::EyeClosedLeft, ArkitBlendshape::EyeBlinkLeft),
    (VrcftParam::EyeClosedRight, ArkitBlendshape::EyeBlinkRight),
    (VrcftParam::EyeWideLeft, ArkitBlendshape::EyeWideLeft),
    (VrcftParam::EyeWideRight, ArkitBlendshape::EyeWideRight),
    (VrcftParam::EyeSquintLeft, ArkitBlendshape::EyeSquintLeft),
    (VrcftParam::EyeSquintRight, ArkitBlendshape::EyeSquintRight),
    (VrcftParam::BrowPinchLeft, ArkitBlendshape::BrowDownLeft),
    (VrcftParam::BrowLowererLeft, ArkitBlendshape::BrowDownLeft),
    (VrcftParam::BrowPinchRight, ArkitBlendshape::BrowDownRight),
    (VrcftParam::BrowLowererRight, ArkitBlendshape::BrowDownRight),
    (VrcftParam::BrowInnerUpLeft, ArkitBlendshape::BrowInnerUp),
    (VrcftParam::BrowInnerUpRight, ArkitBlendshape::BrowInnerUp),
    (
        VrcftParam::BrowOuterUpLeft,
        ArkitBlendshape::BrowOuterUpLeft,
    ),
    (
        VrcftParam::BrowOuterUpRight,
        ArkitBlendshape::BrowOuterUpRight,
    ),
    (VrcftParam::NoseSneerLeft, ArkitBlendshape::NoseSneerLeft),
    (VrcftParam::NoseSneerRight, ArkitBlendshape::NoseSneerRight),
    (VrcftParam::JawOpen, ArkitBlendshape::JawOpen),
    (VrcftParam::JawForward, ArkitBlendshape::JawForward),
    (VrcftParam::CheekPuffLeft, ArkitBlendshape::CheekPuff),
    (VrcftParam::CheekPuffRight, ArkitBlendshape::CheekPuff),
    (
        VrcftParam::CheekSquintLeft,
        ArkitBlendshape::CheekSquintLeft,
    ),
    (
        VrcftParam::CheekSquintRight,
        ArkitBlendshape::CheekSquintRight,
    ),
    (VrcftParam::MouthSmileLeft, ArkitBlendshape::MouthSmileLeft),
    (
        VrcftParam::MouthSmileRight,
        ArkitBlendshape::MouthSmileRight,
    ),
    (VrcftParam::MouthFrownLeft, ArkitBlendshape::MouthFrownLeft),
    (
        VrcftParam::MouthFrownRight,
        ArkitBlendshape::MouthFrownRight,
    ),
    (
        VrcftParam::MouthStretchLeft,
        ArkitBlendshape::MouthStretchLeft,
    ),
    (
        VrcftParam::MouthStretchRight,
        ArkitBlendshape::MouthStretchRight,
    ),
    (VrcftParam::LipPucker, ArkitBlendshape::MouthPucker),
    (VrcftParam::LipFunnel, ArkitBlendshape::MouthFunnel),
];
