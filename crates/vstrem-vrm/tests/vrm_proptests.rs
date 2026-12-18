//! Property-based fuzzing for `vstrem_vrm::load_vrm_bytes` and `parse_vrm_extensions`.

use proptest::prelude::*;
use serde_json::Value;
use vstrem_vrm::{
    LoadedVrmAsset, VrmError, VrmMesh, VrmSkinJoint, build_synthetic_vrm_glb, load_vrm_bytes,
    parse_vrm_extensions,
};

fn assert_mesh_invariants(
    mesh: &VrmMesh,
    skins: &[Vec<VrmSkinJoint>],
) -> Result<(), TestCaseError> {
    let v_len = u32::try_from(mesh.vertices.len()).unwrap_or(u32::MAX);
    prop_assert!(mesh.indices.iter().all(|&idx| idx < v_len));
    prop_assert!(
        mesh.morph_deltas
            .iter()
            .all(|d| d.len() == mesh.vertices.len())
    );
    if let Some(skin_idx) = mesh.skin_index {
        prop_assert!(skin_idx < skins.len());
        let j_len = u32::try_from(skins[skin_idx].len()).unwrap_or(u32::MAX);
        prop_assert!(
            mesh.vertices
                .iter()
                .all(|v| v.joints.iter().all(|&j| j < j_len))
        );
    }
    for tex in [
        &mesh.base_texture,
        &mesh.shade_texture,
        &mesh.emissive_texture,
        &mesh.matcap_texture,
    ]
    .into_iter()
    .flatten()
    {
        prop_assert_eq!(
            tex.rgba.len(),
            usize::try_from(tex.width * tex.height * 4).unwrap_or(0)
        );
    }
    Ok(())
}

fn assert_loaded_vrm_invariants(asset: &LoadedVrmAsset) -> Result<(), TestCaseError> {
    for mesh in &asset.meshes {
        assert_mesh_invariants(mesh, &asset.skins)?;
    }
    prop_assert!(
        asset
            .skins
            .iter()
            .flatten()
            .all(|j| j.node_index < asset.nodes.len())
    );
    prop_assert!(
        asset
            .spring_chains
            .iter()
            .flat_map(|c| &c.joint_nodes)
            .all(|&n| n < asset.nodes.len())
    );
    Ok(())
}

#[test]
fn rejects_empty_and_truncated_glb_headers() {
    assert!(matches!(load_vrm_bytes(b""), Err(VrmError::Parse(_))));
    assert!(matches!(load_vrm_bytes(b"glTF"), Err(VrmError::Parse(_))));
    let glb = build_synthetic_vrm_glb();
    assert!(load_vrm_bytes(&glb[..glb.len().min(32)]).is_err());
}

proptest! {
    #[test]
    fn load_vrm_bytes_never_panics_on_arbitrary_bytes(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = load_vrm_bytes(&bytes);
    }

    #[test]
    fn load_vrm_bytes_never_panics_on_truncated_or_mutated_glb(
        cut in 0_usize..4096,
        flip_idx in 0_usize..4096,
        flip_mask in any::<u8>(),
    ) {
        let mut glb = build_synthetic_vrm_glb();
        if !glb.is_empty() {
            let idx = flip_idx % glb.len();
            glb[idx] ^= flip_mask;
            let len = cut.min(glb.len());
            if let Ok(asset) = load_vrm_bytes(&glb[..len]) {
                assert_loaded_vrm_invariants(&asset)?;
            }
        }
    }

    #[test]
    fn synthetic_vrm_asset_always_satisfies_structural_invariants(
        _seed in 0_u8..4_u8,
    ) {
        let glb = build_synthetic_vrm_glb();
        let Ok(asset) = load_vrm_bytes(&glb) else {
            return Err(TestCaseError::fail("synthetic GLB failed to load"));
        };
        assert_loaded_vrm_invariants(&asset)?;
        prop_assert!(asset.meshes[0].vertices[2].position[0] < 0.0);
        prop_assert!(asset.meshes[0].morph_deltas[0][2][0] < 0.0);
        prop_assert!(asset.meshes[0].morph_deltas[1][1][1] < 0.0);
    }

    #[test]
    fn load_vrm_bytes_and_parse_ext_never_panic_on_corrupted_gltf_json(
        raw_json in "[ -~]{0,256}",
    ) {
        let _ = load_vrm_bytes(raw_json.as_bytes());
        if let Ok(val) = serde_json::from_str::<Value>(&raw_json) {
            let _ = parse_vrm_extensions(&val);
        }
    }
}
