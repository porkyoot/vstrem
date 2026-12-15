//! VRM 0.x and VRM 1.0 glTF 2.0 loader, pure extension parser, and synthetic test VRM builder.

pub mod bones;
pub mod loader;
mod mesh_read;
pub mod parse_ext;
mod schema;
mod schema_vrm0x;
pub mod synth;
pub mod types;

pub use self::loader::{load_vrm_bytes, load_vrm_file};
pub use self::parse_ext::{ParsedVrmExtensions, parse_vrm_extensions};
pub use self::synth::build_synthetic_vrm_glb;
pub use self::types::{
    LoadedVrmAsset, MorphBind, ParsedSpringChain, VrmExpressionBinding, VrmMesh, VrmNode,
    VrmSkinJoint, VrmTexture, VrmVertex,
};
