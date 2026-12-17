//! Canonical `camelCase` `ARKit` blendshape names and case-insensitive lookup.

use super::arkit::ArkitBlendshape;

impl ArkitBlendshape {
    /// Returns the official `ARKit` `camelCase` blendshape name (e.g. `"eyeBlinkLeft"`).
    #[must_use]
    pub const fn as_arkit_name(self) -> &'static str {
        if let Some(name) = eye_left_name(self) {
            return name;
        }
        if let Some(name) = eye_right_name(self) {
            return name;
        }
        if let Some(name) = jaw_mouth_upper_name(self) {
            return name;
        }
        if let Some(name) = mouth_mid_name(self) {
            return name;
        }
        if let Some(name) = mouth_lower_name(self) {
            return name;
        }
        if let Some(name) = brow_name(self) {
            return name;
        }
        cheek_nose_tongue_name(self)
    }

    /// Parses an `ARKit` blendshape name case-insensitively with zero heap allocation.
    #[must_use]
    pub const fn from_name_ignore_ascii_case(raw: &str) -> Option<Self> {
        let mut i = 0;
        while i < Self::ALL.len() {
            let shape = Self::ALL[i];
            if shape.as_arkit_name().eq_ignore_ascii_case(raw) {
                return Some(shape);
            }
            i += 1;
        }
        None
    }
}

const fn eye_left_name(shape: ArkitBlendshape) -> Option<&'static str> {
    match shape {
        ArkitBlendshape::EyeBlinkLeft => Some("eyeBlinkLeft"),
        ArkitBlendshape::EyeLookDownLeft => Some("eyeLookDownLeft"),
        ArkitBlendshape::EyeLookInLeft => Some("eyeLookInLeft"),
        ArkitBlendshape::EyeLookOutLeft => Some("eyeLookOutLeft"),
        ArkitBlendshape::EyeLookUpLeft => Some("eyeLookUpLeft"),
        ArkitBlendshape::EyeSquintLeft => Some("eyeSquintLeft"),
        ArkitBlendshape::EyeWideLeft => Some("eyeWideLeft"),
        _ => None,
    }
}

const fn eye_right_name(shape: ArkitBlendshape) -> Option<&'static str> {
    match shape {
        ArkitBlendshape::EyeBlinkRight => Some("eyeBlinkRight"),
        ArkitBlendshape::EyeLookDownRight => Some("eyeLookDownRight"),
        ArkitBlendshape::EyeLookInRight => Some("eyeLookInRight"),
        ArkitBlendshape::EyeLookOutRight => Some("eyeLookOutRight"),
        ArkitBlendshape::EyeLookUpRight => Some("eyeLookUpRight"),
        ArkitBlendshape::EyeSquintRight => Some("eyeSquintRight"),
        ArkitBlendshape::EyeWideRight => Some("eyeWideRight"),
        _ => None,
    }
}

const fn jaw_mouth_upper_name(shape: ArkitBlendshape) -> Option<&'static str> {
    match shape {
        ArkitBlendshape::JawForward => Some("jawForward"),
        ArkitBlendshape::JawLeft => Some("jawLeft"),
        ArkitBlendshape::JawRight => Some("jawRight"),
        ArkitBlendshape::JawOpen => Some("jawOpen"),
        ArkitBlendshape::MouthClose => Some("mouthClose"),
        ArkitBlendshape::MouthFunnel => Some("mouthFunnel"),
        ArkitBlendshape::MouthPucker => Some("mouthPucker"),
        ArkitBlendshape::MouthLeft => Some("mouthLeft"),
        ArkitBlendshape::MouthRight => Some("mouthRight"),
        _ => None,
    }
}

const fn mouth_mid_name(shape: ArkitBlendshape) -> Option<&'static str> {
    match shape {
        ArkitBlendshape::MouthSmileLeft => Some("mouthSmileLeft"),
        ArkitBlendshape::MouthSmileRight => Some("mouthSmileRight"),
        ArkitBlendshape::MouthFrownLeft => Some("mouthFrownLeft"),
        ArkitBlendshape::MouthFrownRight => Some("mouthFrownRight"),
        ArkitBlendshape::MouthDimpleLeft => Some("mouthDimpleLeft"),
        ArkitBlendshape::MouthDimpleRight => Some("mouthDimpleRight"),
        ArkitBlendshape::MouthStretchLeft => Some("mouthStretchLeft"),
        ArkitBlendshape::MouthStretchRight => Some("mouthStretchRight"),
        ArkitBlendshape::MouthRollLower => Some("mouthRollLower"),
        _ => None,
    }
}

const fn mouth_lower_name(shape: ArkitBlendshape) -> Option<&'static str> {
    match shape {
        ArkitBlendshape::MouthRollUpper => Some("mouthRollUpper"),
        ArkitBlendshape::MouthShrugLower => Some("mouthShrugLower"),
        ArkitBlendshape::MouthShrugUpper => Some("mouthShrugUpper"),
        ArkitBlendshape::MouthPressLeft => Some("mouthPressLeft"),
        ArkitBlendshape::MouthPressRight => Some("mouthPressRight"),
        ArkitBlendshape::MouthLowerDownLeft => Some("mouthLowerDownLeft"),
        ArkitBlendshape::MouthLowerDownRight => Some("mouthLowerDownRight"),
        ArkitBlendshape::MouthUpperUpLeft => Some("mouthUpperUpLeft"),
        ArkitBlendshape::MouthUpperUpRight => Some("mouthUpperUpRight"),
        _ => None,
    }
}

const fn brow_name(shape: ArkitBlendshape) -> Option<&'static str> {
    match shape {
        ArkitBlendshape::BrowDownLeft => Some("browDownLeft"),
        ArkitBlendshape::BrowDownRight => Some("browDownRight"),
        ArkitBlendshape::BrowInnerUp => Some("browInnerUp"),
        ArkitBlendshape::BrowOuterUpLeft => Some("browOuterUpLeft"),
        ArkitBlendshape::BrowOuterUpRight => Some("browOuterUpRight"),
        _ => None,
    }
}

const fn cheek_nose_tongue_name(shape: ArkitBlendshape) -> &'static str {
    match shape {
        ArkitBlendshape::CheekPuff => "cheekPuff",
        ArkitBlendshape::CheekSquintLeft => "cheekSquintLeft",
        ArkitBlendshape::CheekSquintRight => "cheekSquintRight",
        ArkitBlendshape::NoseSneerLeft => "noseSneerLeft",
        ArkitBlendshape::NoseSneerRight => "noseSneerRight",
        ArkitBlendshape::TongueOut => "tongueOut",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::ArkitBlendshape;

    #[test]
    fn all_52_shapes_have_unique_camel_case_names_and_roundtrip() {
        for shape in ArkitBlendshape::ALL {
            let name = shape.as_arkit_name();
            assert_ne!(name, "");
            assert!(name.starts_with(|c: char| c.is_ascii_lowercase()));
            assert_eq!(
                ArkitBlendshape::from_name_ignore_ascii_case(name),
                Some(shape)
            );
            let pascal = format!("{shape:?}");
            assert_eq!(
                ArkitBlendshape::from_name_ignore_ascii_case(&pascal),
                Some(shape)
            );
        }
        assert_eq!(
            ArkitBlendshape::from_name_ignore_ascii_case("unknown"),
            None
        );
    }
}
