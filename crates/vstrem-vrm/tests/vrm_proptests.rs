//! Property-based fuzzing for `vstrem_vrm::load_vrm_bytes` and `parse_vrm_extensions`.

use proptest::prelude::*;
use serde_json::Value;
use vstrem_vrm::{VrmError, build_synthetic_vrm_glb, load_vrm_bytes, parse_vrm_extensions};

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
            let _ = load_vrm_bytes(&glb[..len]);
        }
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
