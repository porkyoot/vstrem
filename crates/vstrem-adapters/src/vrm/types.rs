//! Leaf data types for loaded VRM 0.x / 1.0 assets, morph bindings, and `SpringBone` chains.

use std::collections::BTreeMap;

use glam::{Mat4, Quat, Vec3};
use vstrem_domain::{HumanoidBone, UnitFloat, VrmMetadata};

pub use super::material_types::{
    MToonMaterialParams, MaterialAlphaMode, MaterialColorBind, MaterialColorChannel,
    TextureTransformBind, UvTransform,
};

/// Single morph target bind connecting a VRM expression to a glTF morph target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MorphBind {
    /// glTF node (VRM 1.0) or mesh (VRM 0.x) index.
    pub target_node_or_mesh: usize,
    /// Morph target index within the primitive.
    pub morph_index: usize,
    /// Normalized bind weight in `[0.0, 1.0]`.
    pub weight: f32,
}

/// Parsed expression binding mapping a VRM expression name to morph, UV, and color binds.
#[derive(Debug, Clone, PartialEq)]
pub struct VrmExpressionBinding {
    /// Canonical expression name (e.g. `"happy"`, `"blinkLeft"`, `"aa"`, `"neutral"`).
    pub name: String,
    /// Whether weight snaps to `0.0` or `1.0` at `0.5` threshold (`isBinary`).
    pub is_binary: bool,
    /// Weighted morph target bindings.
    pub morph_binds: Vec<MorphBind>,
    /// Weighted UV texture transform bindings (`textureTransformBinds` / `_MainTex_ST`).
    pub texture_transform_binds: Vec<TextureTransformBind>,
    /// Weighted material color bindings (`materialColorBinds` / `_Color` / `_ShadeColor`).
    pub material_color_binds: Vec<MaterialColorBind>,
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

/// Decoded `RGBA8` texture image extracted from a glTF material texture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VrmTexture {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Tightly packed `RGBA8` texels (`width * height * 4` bytes).
    pub rgba: Vec<u8>,
}

/// Extracted mesh primitive ready for `wgpu` upload.
#[derive(Debug, Clone, PartialEq)]
pub struct VrmMesh {
    /// Source glTF mesh index.
    pub mesh_index: usize,
    /// glTF node index referencing this mesh, if any.
    pub node_index: Option<usize>,
    /// glTF skin index driving this mesh, if skinned.
    pub skin_index: Option<usize>,
    /// Source glTF material index, if any.
    pub material_index: Option<usize>,
    /// Mesh vertices in bind pose.
    pub vertices: Vec<VrmVertex>,
    /// Triangle index list.
    pub indices: Vec<u32>,
    /// Base diffuse RGBA color in linear space.
    pub base_color: [f32; 4],
    /// Shade/shadow tint RGBA for `MToon` shading.
    pub shade_color: [f32; 4],
    /// Base `KHR_texture_transform` UV offset, scale, and rotation.
    pub base_uv_transform: UvTransform,
    /// glTF 2.0 / VRM 1.0 alpha blending mode (`Opaque`, `Mask`, `Blend`).
    pub alpha_mode: MaterialAlphaMode,
    /// `MToon` 1.0 / 0.x shading and render-queue parameters.
    pub mtoon: MToonMaterialParams,
    /// Optional decoded base color texture from the glTF material.
    pub base_texture: Option<VrmTexture>,
    /// Optional decoded `MToon` shade multiply texture.
    pub shade_texture: Option<VrmTexture>,
    /// Optional decoded emissive texture.
    pub emissive_texture: Option<VrmTexture>,
    /// Optional decoded `MToon` view-space `MatCap` texture.
    pub matcap_texture: Option<VrmTexture>,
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
    /// All skinning joint palettes indexed by glTF skin index.
    pub skins: Vec<Vec<VrmSkinJoint>>,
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
