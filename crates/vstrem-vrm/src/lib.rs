//! VRM 0.x and VRM 1.0 glTF 2.0 loader, pure extension parser, and synthetic test VRM builder.

pub mod bones;
pub mod bounds;
pub mod calibration;
mod calibration_limbs;
mod calibration_mesh;
pub mod error;
pub mod hierarchy;
pub mod loader;
mod material_read;
mod material_read_vrm0x;
mod material_types;
mod mesh_read;
pub mod parse_ext;
mod schema;
mod schema_spring;
mod schema_vrm0x;
pub mod synth;
pub mod types;
pub mod validate;
mod vertex_read;

pub use self::bounds::compute_bind_pose_bounds;
pub use self::calibration::build_asymmetric_calibration_vrm;
pub use self::error::VrmError;
pub use self::loader::load_vrm_bytes;
pub use self::parse_ext::{ParsedVrmExtensions, parse_vrm_extensions};
pub use self::synth::build_synthetic_vrm_glb;
pub use self::types::{
    LoadedVrmAsset, MToonMaterialParams, MaterialAlphaMode, MaterialColorBind,
    MaterialColorChannel, MorphBind, ParsedSpringChain, TextureTransformBind, UvTransform,
    VrmExpressionBinding, VrmMesh, VrmNode, VrmSkinJoint, VrmTexture, VrmVertex,
};
