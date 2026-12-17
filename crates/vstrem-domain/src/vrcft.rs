//! Complete typed catalog of supported `VRChat` Face Tracking v2 (`Unified Expressions`) parameters.

use serde::{Deserialize, Serialize};

/// Complete typed catalog of supported `VRChat` Face Tracking v2 (`Unified Expressions`) parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VrcftParam {
    /// Combined left eyelid `[0..0.8]` closed-to-neutral, `(0.8..1.0]` neutral-to-wide.
    EyeLidLeft,
    /// Combined right eyelid `[0..0.8]` closed-to-neutral, `(0.8..1.0]` neutral-to-wide.
    EyeLidRight,
    /// Discrete left eyelid closure `[0, 1]`.
    EyeClosedLeft,
    /// Discrete right eyelid closure `[0, 1]`.
    EyeClosedRight,
    /// Discrete left eye widen `[0, 1]`.
    EyeWideLeft,
    /// Discrete right eye widen `[0, 1]`.
    EyeWideRight,
    /// Signed left eye horizontal gaze `[-1, 1]`.
    EyeLeftX,
    /// Signed right eye horizontal gaze `[-1, 1]`.
    EyeRightX,
    /// Combined signed vertical gaze `[-1, 1]`.
    EyeY,
    /// Signed left eye vertical gaze `[-1, 1]`.
    EyeLeftY,
    /// Signed right eye vertical gaze `[-1, 1]`.
    EyeRightY,
    /// Left eye squint `[0, 1]`.
    EyeSquintLeft,
    /// Right eye squint `[0, 1]`.
    EyeSquintRight,
    /// Pupil dilation `[0, 1]`.
    EyeDilation,
    /// Left brow pinch `[0, 1]`.
    BrowPinchLeft,
    /// Right brow pinch `[0, 1]`.
    BrowPinchRight,
    /// Left brow lowerer `[0, 1]`.
    BrowLowererLeft,
    /// Right brow lowerer `[0, 1]`.
    BrowLowererRight,
    /// Left inner brow raise `[0, 1]`.
    BrowInnerUpLeft,
    /// Right inner brow raise `[0, 1]`.
    BrowInnerUpRight,
    /// Left outer brow raise `[0, 1]`.
    BrowOuterUpLeft,
    /// Right outer brow raise `[0, 1]`.
    BrowOuterUpRight,
    /// Left nose sneer `[0, 1]`.
    NoseSneerLeft,
    /// Right nose sneer `[0, 1]`.
    NoseSneerRight,
    /// Jaw opening `[0, 1]`.
    JawOpen,
    /// Signed jaw horizontal shift `[-1, 1]` (`<0` left, `>0` right).
    JawX,
    /// Jaw forward thrust `[0, 1]`.
    JawForward,
    /// Left cheek puff `[0, 1]`.
    CheekPuffLeft,
    /// Right cheek puff `[0, 1]`.
    CheekPuffRight,
    /// Left cheek suck `[0, 1]`.
    CheekSuckLeft,
    /// Right cheek suck `[0, 1]`.
    CheekSuckRight,
    /// Left cheek squint `[0, 1]`.
    CheekSquintLeft,
    /// Right cheek squint `[0, 1]`.
    CheekSquintRight,
    /// Bilabial lip seal occlusion over jaw opening `[0, 1]`.
    MouthClosed,
    /// Upper lip raise `[0, 1]`.
    MouthUpperUp,
    /// Lower lip depress `[0, 1]`.
    MouthLowerDown,
    /// Signed mouth horizontal shift `[-1, 1]` (`<0` left, `>0` right).
    MouthX,
    /// Left mouth smile `[0, 1]`.
    MouthSmileLeft,
    /// Right mouth smile `[0, 1]`.
    MouthSmileRight,
    /// Left mouth frown `[0, 1]`.
    MouthFrownLeft,
    /// Right mouth frown `[0, 1]`.
    MouthFrownRight,
    /// Left mouth stretch `[0, 1]`.
    MouthStretchLeft,
    /// Right mouth stretch `[0, 1]`.
    MouthStretchRight,
    /// Combined lip pucker `[0, 1]`.
    LipPucker,
    /// Combined lip funnel `[0, 1]`.
    LipFunnel,
    /// Upper lip inward suck `[0, 1]`.
    LipSuckUpper,
    /// Lower lip inward suck `[0, 1]`.
    LipSuckLower,
    /// Tongue extension `[0, 1]`.
    TongueOut,
    /// Signed tongue horizontal offset `[-1, 1]`.
    TongueX,
    /// Signed tongue vertical offset `[-1, 1]`.
    TongueY,
    /// Tongue roll `[0, 1]`.
    TongueRoll,
    /// Tongue upward curl `[0, 1]`.
    TongueCurlUp,
}
