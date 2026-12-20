//! Imperative filesystem wrapper for loading `.vrm` files via pure [`vstrem_vrm`].

use std::path::Path;

pub use vstrem_vrm::{
    LoadedVrmAsset, MToonMaterialParams, MaterialAlphaMode, MaterialColorBind,
    MaterialColorChannel, MorphBind, ParsedSpringChain, ParsedVrmExtensions, TextureTransformBind,
    UvTransform, VrmError, VrmExpressionBinding, VrmMesh, VrmNode, VrmSkinJoint, VrmTexture,
    VrmVertex, bones, build_asymmetric_calibration_vrm, build_synthetic_vrm_glb, load_vrm_bytes,
    parse_vrm_extensions,
};

use crate::error::AdapterError;

/// Loads a `.vrm` file from disk and parses its glTF geometry, skins, textures, morphs, and VRM metadata.
///
/// # Errors
///
/// Returns [`AdapterError::VrmIo`] on filesystem errors or [`AdapterError::VrmParse`] if the file
/// is not a valid VRM 0.x / 1.0 glTF container.
pub fn load_vrm_file(path: &Path) -> Result<LoadedVrmAsset, AdapterError> {
    let bytes = std::fs::read(path).map_err(|source| AdapterError::VrmIo {
        path: path.display().to_string(),
        source,
    })?;
    Ok(vstrem_vrm::load_vrm_bytes(&bytes)?)
}
