//! Leaf data types for loaded VRM 0.x / 1.0 assets, morph bindings, and `SpringBone` chains.

use std::collections::BTreeMap;

use glam::{Mat4, Quat, Vec3};
use vstrem_domain::{HumanoidBone, UnitFloat, VrmMetadata};

/// Single morph target bind connecting a VRM expression to a glTF morph target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MorphBind {
    /// glTF node or mesh index.
    pub target_node_or_mesh: usize,
    /// Morph target index within the primitive.
    pub morph_index: usize,
    /// Normalized bind weight in `[0.0, 1.0]`.
    pub weight: f32,
}

/// Parsed expression binding mapping a VRM expression name to glTF morph target indices.
#[derive(Debug, Clone, PartialEq)]
pub struct VrmExpressionBinding {
    /// Canonical expression name (e.g. `"happy"`, `"blinkLeft"`, `"aa"`).
    pub name: String,
    /// Weighted morph target bindings.
    pub morph_binds: Vec<MorphBind>,
}

/// Parsed `SpringBone` chain referencing glTF node indices.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedSpringChain {
    /// Human-readable chain name.
    pub name: String,
    /// Ordered glTF node indices from chain root to tip.
    pub joint_nodes: Vec<usize>,
    /// Restoring stiffness normalized to `[0.0, 1.0]`.
    pub stiffness: UnitFloat,
    /// Air drag normalized to `[0.0, 1.0]`.
    pub drag_force: UnitFloat,
    /// Gravity influence normalized to `[0.0, 1.0]`.
    pub gravity_power: UnitFloat,
}

/// Single skinned vertex with position, normal, UV, 4 bone joints, and 4 bone weights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VrmVertex {
    /// Local bind-pose position in meters.
    pub position: [f32; 3],
    /// Local bind-pose unit normal.
    pub normal: [f32; 3],
    /// Texture UV coordinates.
    pub uv: [f32; 2],
    /// Four skin joint indices into the skeleton joint array.
    pub joints: [u32; 4],
    /// Four normalized skin joint weights.
    pub weights: [f32; 4],
}

/// Extracted mesh primitive ready for `wgpu` upload.
#[derive(Debug, Clone, PartialEq)]
pub struct VrmMesh {
    /// Source glTF mesh index.
    pub mesh_index: usize,
    /// Mesh vertices in bind pose.
    pub vertices: Vec<VrmVertex>,
    /// Triangle index list.
    pub indices: Vec<u32>,
    /// Base diffuse RGBA color in linear space.
    pub base_color: [f32; 4],
    /// Shade/shadow tint RGBA for `MToon` shading.
    pub shade_color: [f32; 4],
    /// Morph target position deltas: `morph_deltas[target_idx][vertex_idx]`.
    pub morph_deltas: Vec<Vec<[f32; 3]>>,
}

/// Single node in the VRM glTF scene graph.
#[derive(Debug, Clone, PartialEq)]
pub struct VrmNode {
    /// Optional glTF node name.
    pub name: String,
    /// Optional parent node index.
    pub parent: Option<usize>,
    /// Rest local translation in meters.
    pub translation: Vec3,
    /// Rest local rotation quaternion.
    pub rotation: Quat,
    /// Rest local scale.
    pub scale: Vec3,
}

/// Skinning joint mapping a skin joint slot to a glTF node and inverse bind matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VrmSkinJoint {
    /// glTF node index driving this joint.
    pub node_index: usize,
    /// Inverse bind matrix transforming mesh bind space into joint space.
    pub inverse_bind_matrix: Mat4,
}

/// Complete loaded VRM 0.x or 1.0 avatar asset ready for `wgpu` rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedVrmAsset {
    /// Domain structural metadata (`name`, `version`, `humanoid_bones`, `available_morphs`, `spring_chains`).
    pub metadata: VrmMetadata,
    /// Scene graph nodes in glTF index order.
    pub nodes: Vec<VrmNode>,
    /// Mapping from standard [`HumanoidBone`] to glTF node index.
    pub humanoid_node_map: BTreeMap<HumanoidBone, usize>,
    /// Skinning joints and inverse bind matrices.
    pub skin_joints: Vec<VrmSkinJoint>,
    /// Extracted renderable meshes with morph target deltas.
    pub meshes: Vec<VrmMesh>,
    /// Expression-to-morph-target bindings from VRM extensions.
    pub expression_bindings: Vec<VrmExpressionBinding>,
    /// `SpringBone` chains referencing glTF node indices.
    pub spring_chains: Vec<ParsedSpringChain>,
}

/// Extracted extension parts shared by VRM 0.x and VRM 1.0 schema converters.
pub(super) struct ExtractedExtParts {
    pub name: String,
    pub bones: BTreeMap<HumanoidBone, usize>,
    pub expressions: Vec<VrmExpressionBinding>,
    pub springs: Vec<ParsedSpringChain>,
}
