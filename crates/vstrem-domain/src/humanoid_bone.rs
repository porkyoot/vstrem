//! Standard VRM humanoid bone catalog and display labels.

use serde::{Deserialize, Serialize};

/// Standard VRM humanoid bone identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum HumanoidBone {
    /// Pelvis / root humanoid bone.
    Hips,
    /// Lower spine bone.
    Spine,
    /// Mid-chest bone.
    Chest,
    /// Upper chest bone.
    UpperChest,
    /// Neck bone.
    Neck,
    /// Head bone.
    Head,
    /// Left shoulder / clavicle.
    LeftShoulder,
    /// Left upper arm.
    LeftUpperArm,
    /// Left forearm.
    LeftLowerArm,
    /// Left hand wrist.
    LeftHand,
    /// Right shoulder / clavicle.
    RightShoulder,
    /// Right upper arm.
    RightUpperArm,
    /// Right forearm.
    RightLowerArm,
    /// Right hand wrist.
    RightHand,
    /// Left thigh.
    LeftUpperLeg,
    /// Left shin.
    LeftLowerLeg,
    /// Left foot.
    LeftFoot,
    /// Right thigh.
    RightUpperLeg,
    /// Right shin.
    RightLowerLeg,
    /// Right foot.
    RightFoot,
    /// Left eye bone.
    LeftEye,
    /// Right eye bone.
    RightEye,
    /// Jaw bone.
    Jaw,
}

impl HumanoidBone {
    /// Canonical display identifier for humanoid bone badges (`screen-04`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hips
            | Self::Spine
            | Self::Chest
            | Self::UpperChest
            | Self::Neck
            | Self::Head
            | Self::Jaw => self.torso_head_label(),
            Self::LeftShoulder
            | Self::LeftUpperArm
            | Self::LeftLowerArm
            | Self::LeftHand
            | Self::RightShoulder
            | Self::RightUpperArm
            | Self::RightLowerArm
            | Self::RightHand => self.arm_label(),
            Self::LeftUpperLeg
            | Self::LeftLowerLeg
            | Self::LeftFoot
            | Self::RightUpperLeg
            | Self::RightLowerLeg
            | Self::RightFoot
            | Self::LeftEye
            | Self::RightEye => self.leg_eye_label(),
        }
    }

    const fn torso_head_label(self) -> &'static str {
        match self {
            Self::Hips => "Hips",
            Self::Spine => "Spine",
            Self::Chest => "Chest",
            Self::UpperChest => "UpperChest",
            Self::Neck => "Neck",
            Self::Head => "Head",
            _ => "Jaw",
        }
    }

    const fn arm_label(self) -> &'static str {
        match self {
            Self::LeftShoulder => "LeftShoulder",
            Self::LeftUpperArm => "LeftUpperArm",
            Self::LeftLowerArm => "LeftLowerArm",
            Self::LeftHand => "LeftHand",
            Self::RightShoulder => "RightShoulder",
            Self::RightUpperArm => "RightUpperArm",
            Self::RightLowerArm => "RightLowerArm",
            _ => "RightHand",
        }
    }

    const fn leg_eye_label(self) -> &'static str {
        match self {
            Self::LeftUpperLeg => "LeftUpperLeg",
            Self::LeftLowerLeg => "LeftLowerLeg",
            Self::LeftFoot => "LeftFoot",
            Self::RightUpperLeg => "RightUpperLeg",
            Self::RightLowerLeg => "RightLowerLeg",
            Self::RightFoot => "RightFoot",
            Self::LeftEye => "LeftEye",
            _ => "RightEye",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HumanoidBone;

    #[test]
    fn all_humanoid_bones_produce_distinct_non_empty_labels() {
        let bones = [
            HumanoidBone::Hips,
            HumanoidBone::Spine,
            HumanoidBone::Chest,
            HumanoidBone::UpperChest,
            HumanoidBone::Neck,
            HumanoidBone::Head,
            HumanoidBone::LeftShoulder,
            HumanoidBone::LeftUpperArm,
            HumanoidBone::LeftLowerArm,
            HumanoidBone::LeftHand,
            HumanoidBone::RightShoulder,
            HumanoidBone::RightUpperArm,
            HumanoidBone::RightLowerArm,
            HumanoidBone::RightHand,
            HumanoidBone::LeftUpperLeg,
            HumanoidBone::LeftLowerLeg,
            HumanoidBone::LeftFoot,
            HumanoidBone::RightUpperLeg,
            HumanoidBone::RightLowerLeg,
            HumanoidBone::RightFoot,
            HumanoidBone::LeftEye,
            HumanoidBone::RightEye,
            HumanoidBone::Jaw,
        ];
        let labels: std::collections::BTreeSet<&str> =
            bones.into_iter().map(HumanoidBone::label).collect();
        assert_eq!(labels.len(), 23);
    }
}
