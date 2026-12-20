//! Lot 7 TDD verification of `expression_bindings` bounds validation in `vstrem-vrm`.

use vstrem_domain::VrmVersion;
use vstrem_vrm::{
    MaterialColorBind, MaterialColorChannel, MorphBind, TextureTransformBind, VrmError,
    build_synthetic_vrm_glb, load_vrm_bytes, validate::validate_loaded_asset,
};

#[test]
fn rejects_out_of_bounds_morph_bindings_in_vrm1_and_vrm0x() -> Result<(), VrmError> {
    let base = load_vrm_bytes(&build_synthetic_vrm_glb())?;
    assert!(validate_loaded_asset(&base).is_ok());

    let mut bad_node = base.clone();
    bad_node.expression_bindings[0].morph_binds.push(MorphBind {
        target_node_or_mesh: 999,
        morph_index: 0,
        weight: 1.0,
    });
    assert!(matches!(
        validate_loaded_asset(&bad_node),
        Err(VrmError::InvalidBounds(_))
    ));

    let mut bad_morph_idx = base.clone();
    let valid_target = bad_morph_idx.meshes[0].node_index.unwrap_or(0);
    let exact_oob = bad_morph_idx.meshes[0].morph_deltas.len();
    bad_morph_idx.expression_bindings[0]
        .morph_binds
        .push(MorphBind {
            target_node_or_mesh: valid_target,
            morph_index: exact_oob,
            weight: 1.0,
        });
    assert!(matches!(
        validate_loaded_asset(&bad_morph_idx),
        Err(VrmError::InvalidBounds(_))
    ));

    let mut vrm0_empty_meshes = base.clone();
    vrm0_empty_meshes.metadata.version = VrmVersion::Vrm0x;
    vrm0_empty_meshes.meshes.clear();
    let oob_node = vrm0_empty_meshes.nodes.len() + 1;
    vrm0_empty_meshes.expression_bindings[0].morph_binds[0].target_node_or_mesh = oob_node;
    assert!(validate_loaded_asset(&vrm0_empty_meshes).is_ok());

    let mut bad_vrm0_mesh = base;
    bad_vrm0_mesh.metadata.version = VrmVersion::Vrm0x;
    bad_vrm0_mesh.expression_bindings[0].morph_binds[0].target_node_or_mesh = 42;
    assert!(matches!(
        validate_loaded_asset(&bad_vrm0_mesh),
        Err(VrmError::InvalidBounds(_))
    ));
    Ok(())
}

#[test]
fn rejects_out_of_bounds_material_color_and_uv_bindings() -> Result<(), VrmError> {
    let base = load_vrm_bytes(&build_synthetic_vrm_glb())?;
    let mut bad_color = base.clone();
    bad_color.expression_bindings[0]
        .material_color_binds
        .push(MaterialColorBind {
            material_index: 77,
            channel: MaterialColorChannel::BaseColor,
            target_value: [1.0, 0.5, 0.5, 1.0],
        });
    assert!(matches!(
        validate_loaded_asset(&bad_color),
        Err(VrmError::InvalidBounds(_))
    ));

    let mut nan_color = base.clone();
    let valid_mat = nan_color.meshes[0].material_index.unwrap_or(0);
    nan_color.expression_bindings[0]
        .material_color_binds
        .push(MaterialColorBind {
            material_index: valid_mat,
            channel: MaterialColorChannel::BaseColor,
            target_value: [f32::NAN, 0.5, 0.5, 1.0],
        });
    assert!(matches!(
        validate_loaded_asset(&nan_color),
        Err(VrmError::InvalidBounds(_))
    ));

    let mut bad_uv = base;
    bad_uv.expression_bindings[0]
        .texture_transform_binds
        .push(TextureTransformBind {
            material_index: 88,
            scale: [1.0, 1.0],
            offset: [0.0, 0.0],
        });
    assert!(matches!(
        validate_loaded_asset(&bad_uv),
        Err(VrmError::InvalidBounds(_))
    ));
    Ok(())
}
