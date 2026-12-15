//! Pure VRM 0.x / 1.0 humanoid bone name and expression preset normalizers.

use vstrem_domain::HumanoidBone;

const HUMANOID_BONE_TABLE: &[(&str, HumanoidBone)] = &[
    ("hips", HumanoidBone::Hips),
    ("spine", HumanoidBone::Spine),
    ("chest", HumanoidBone::Chest),
    ("upperchest", HumanoidBone::UpperChest),
    ("neck", HumanoidBone::Neck),
    ("head", HumanoidBone::Head),
    ("leftshoulder", HumanoidBone::LeftShoulder),
    ("leftupperarm", HumanoidBone::LeftUpperArm),
    ("leftlowerarm", HumanoidBone::LeftLowerArm),
    ("lefthand", HumanoidBone::LeftHand),
    ("rightshoulder", HumanoidBone::RightShoulder),
    ("rightupperarm", HumanoidBone::RightUpperArm),
    ("rightlowerarm", HumanoidBone::RightLowerArm),
    ("righthand", HumanoidBone::RightHand),
    ("leftupperleg", HumanoidBone::LeftUpperLeg),
    ("leftlowerleg", HumanoidBone::LeftLowerLeg),
    ("leftfoot", HumanoidBone::LeftFoot),
    ("rightupperleg", HumanoidBone::RightUpperLeg),
    ("rightlowerleg", HumanoidBone::RightLowerLeg),
    ("rightfoot", HumanoidBone::RightFoot),
    ("lefteye", HumanoidBone::LeftEye),
    ("righteye", HumanoidBone::RightEye),
    ("jaw", HumanoidBone::Jaw),
];

const VRM0X_PRESET_TABLE: &[(&str, &str)] = &[
    ("joy", "happy"),
    ("sorrow", "sad"),
    ("fun", "relaxed"),
    ("blink_l", "blinkLeft"),
    ("blink_r", "blinkRight"),
    ("a", "aa"),
    ("i", "ih"),
    ("u", "ou"),
    ("e", "ee"),
    ("o", "oh"),
];

/// Maps a VRM 0.x or VRM 1.0 humanoid bone name string to [`HumanoidBone`].
#[must_use]
pub fn parse_humanoid_bone_name(name: &str) -> Option<HumanoidBone> {
    let lower = name.to_ascii_lowercase();
    HUMANOID_BONE_TABLE
        .iter()
        .find_map(|&(key, bone)| (key == lower).then_some(bone))
}

/// Normalizes legacy VRM 0.x expression preset names to VRM 1.0 canonical names.
#[must_use]
pub fn normalize_vrm0x_preset_name(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    VRM0X_PRESET_TABLE
        .iter()
        .find_map(|&(key, mapped)| (key == lower).then(|| mapped.to_owned()))
        .unwrap_or_else(|| raw.to_owned())
}

#[cfg(test)]
mod tests {
    use vstrem_domain::HumanoidBone;

    use super::{normalize_vrm0x_preset_name, parse_humanoid_bone_name};

    #[test]
    fn parses_vrm_humanoid_bone_names_and_normalizes_vrm0x_presets() {
        assert_eq!(parse_humanoid_bone_name("head"), Some(HumanoidBone::Head));
        assert_eq!(parse_humanoid_bone_name("Hips"), Some(HumanoidBone::Hips));
        assert_eq!(
            parse_humanoid_bone_name("leftHand"),
            Some(HumanoidBone::LeftHand)
        );
        assert_eq!(parse_humanoid_bone_name("unknownBone"), None);

        assert_eq!(normalize_vrm0x_preset_name("Joy"), "happy");
        assert_eq!(normalize_vrm0x_preset_name("Sorrow"), "sad");
        assert_eq!(normalize_vrm0x_preset_name("Blink_L"), "blinkLeft");
        assert_eq!(normalize_vrm0x_preset_name("A"), "aa");
        assert_eq!(normalize_vrm0x_preset_name("custom"), "custom");
    }
}
