//! Pure VRM asset path invariant, humanoid bone catalog, and VRM metadata.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::error::DomainError;
use super::primitives::UnitFloat;

/// Validated pure `.vrm` asset path (zero filesystem I/O).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct AvatarAssetPath(String);

impl TryFrom<String> for AvatarAssetPath {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl AvatarAssetPath {
    /// Validates a `.vrm` asset path string without performing any filesystem I/O.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InvalidAvatarPath`] if the path is empty, contains NUL bytes,
    /// contains parent directory traversal (`..`), or does not end with `.vrm`.
    pub fn new(raw: impl Into<String>) -> Result<Self, DomainError> {
        let path = raw.into();
        if path.trim().is_empty() {
            return Err(DomainError::InvalidAvatarPath("path must not be empty"));
        }
        if path.contains('\0') {
            return Err(DomainError::InvalidAvatarPath("path must not contain NUL"));
        }
        if path.split(['/', '\\']).any(|seg| seg == "..") {
            return Err(DomainError::InvalidAvatarPath(
                "path must not contain parent traversal",
            ));
        }
        let has_vrm_ext = path
            .rsplit_once('.')
            .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("vrm"));
        if !has_vrm_ext {
            return Err(DomainError::InvalidAvatarPath(
                "path must have .vrm extension",
            ));
        }
        Ok(Self(path))
    }

    /// Returns the validated `.vrm` path string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// VRM specification version detected from a loaded `.vrm` glTF container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VrmVersion {
    /// Legacy VRM 0.x (`VRM` glTF extension).
    Vrm0x,
    /// Modern VRM 1.0 (`VRMC_vrm` glTF extension).
    Vrm10,
}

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

/// Descriptor for a VRM `SpringBone` secondary-motion chain (hair, ears, ribbons, cloth).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpringBoneChain {
    /// Human-readable or glTF node chain name.
    pub name: String,
    /// Ordered bone names from chain root to tip.
    pub bone_names: Vec<String>,
    /// Restoring stiffness normalized to `[0.0, 1.0]`.
    pub stiffness: UnitFloat,
    /// Air drag / damping normalized to `[0.0, 1.0]`.
    pub drag_force: UnitFloat,
    /// Gravity influence normalized to `[0.0, 1.0]`.
    pub gravity_power: UnitFloat,
}

/// Pure structural metadata extracted from a loaded VRM avatar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VrmMetadata {
    /// Avatar display title from VRM meta block.
    pub name: String,
    /// Detected VRM specification version (`0.x` or `1.0`).
    pub version: VrmVersion,
    /// Set of standard humanoid bones detected in the skeleton.
    pub humanoid_bones: BTreeSet<HumanoidBone>,
    /// Set of available morph / blendshape names detected on the avatar.
    pub available_morphs: BTreeSet<String>,
    /// `SpringBone` chains detected on the avatar.
    pub spring_chains: Vec<SpringBoneChain>,
}

impl VrmMetadata {
    /// Creates an empty [`VrmMetadata`] descriptor with the given name and VRM version.
    #[must_use]
    pub fn new(name: impl Into<String>, version: VrmVersion) -> Self {
        Self {
            name: name.into(),
            version,
            humanoid_bones: BTreeSet::new(),
            available_morphs: BTreeSet::new(),
            spring_chains: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AvatarAssetPath, DomainError, VrmMetadata, VrmVersion};

    #[test]
    fn validates_avatar_paths_and_constructs_metadata() -> Result<(), DomainError> {
        assert!(AvatarAssetPath::new("   ").is_err());
        assert!(AvatarAssetPath::new("a\0b.vrm").is_err());
        assert!(AvatarAssetPath::new("../escape.vrm").is_err());
        assert!(AvatarAssetPath::new("model.gltf").is_err());
        let ok = AvatarAssetPath::new("models/kuro.vrm")?;
        assert_eq!(ok.as_str(), "models/kuro.vrm");

        let meta = VrmMetadata::new("Kuro", VrmVersion::Vrm0x);
        assert_eq!(meta.name, "Kuro");
        assert_eq!(meta.version, VrmVersion::Vrm0x);
        assert_eq!(meta.spring_chains.len(), 0);
        Ok(())
    }
}
