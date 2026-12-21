//! Property-based and boundary tests for `vstrem-ipc` `camd_debug` wire framing.

use proptest::prelude::*;
use vstrem_ipc::{
    CamdDebugFrame, CamdDebugMeta, IpcError, MAX_CAMD_DEBUG_FRAME_BYTES, decode_camd_debug_frame,
    encode_camd_debug_frame,
};

fn full_468_frame() -> CamdDebugFrame {
    CamdDebugFrame {
        meta: CamdDebugMeta {
            seq: 42,
            frame_w: 640,
            frame_h: 480,
            thumb_w: 320,
            thumb_h: 240,
            confidence: 0.94,
            face_tracked: true,
            hold_frames: 0,
            capture_ms: 1.5,
            infer_ms: 4.2,
            roi_norm: [0.25, 0.2, 0.5, 0.6],
            raw_euler_deg: [5.5, -2.5, 1.2],
            filtered_euler_deg: [4.0, -2.0, 1.0],
            jaw_open: 0.35,
            blink_lr: [0.1, 0.2],
            mirror_x: true,
        },
        landmarks_norm: (0_u16..468)
            .map(|i| [f32::from(i) / 468.0, 1.0 - f32::from(i) / 468.0])
            .collect(),
        rgb_thumb: vec![128_u8; 320 * 240 * 3],
    }
}

#[test]
fn roundtrips_468_landmarks_and_320x240_frame() -> Result<(), IpcError> {
    let frame = full_468_frame();
    let wire = encode_camd_debug_frame(&frame)?;
    assert!(wire.len() < MAX_CAMD_DEBUG_FRAME_BYTES);
    let decoded = decode_camd_debug_frame(&wire)?;
    assert_eq!(decoded.meta, frame.meta);
    assert_eq!(decoded.rgb_thumb.len(), 320 * 240 * 3);
    assert_eq!(decoded.landmarks_norm.len(), 468);
    for (a, b) in frame
        .landmarks_norm
        .iter()
        .zip(decoded.landmarks_norm.iter())
    {
        assert!((a[0] - b[0]).abs() < 2e-5 && (a[1] - b[1]).abs() < 2e-5);
    }
    Ok(())
}

#[test]
fn rejects_corrupt_and_oversized_camd_debug_frames() -> Result<(), IpcError> {
    let frame = full_468_frame();
    let wire = encode_camd_debug_frame(&frame)?;
    let mut bad_magic = wire.clone();
    bad_magic[0] ^= 0xFF;
    assert!(matches!(
        decode_camd_debug_frame(&bad_magic),
        Err(IpcError::Codec(_))
    ));
    let mut trailing = wire.clone();
    trailing.push(0);
    assert!(matches!(
        decode_camd_debug_frame(&trailing),
        Err(IpcError::Codec(_))
    ));
    assert!(matches!(
        decode_camd_debug_frame(&wire[..wire.len() - 5]),
        Err(IpcError::Codec(_))
    ));
    let mut bad_rgb = frame;
    bad_rgb.rgb_thumb.pop();
    assert!(matches!(
        encode_camd_debug_frame(&bad_rgb),
        Err(IpcError::Codec(_))
    ));
    let oversized_frame = CamdDebugFrame {
        meta: CamdDebugMeta {
            thumb_w: 640,
            thumb_h: 480,
            ..full_468_frame().meta
        },
        landmarks_norm: Vec::new(),
        rgb_thumb: vec![0_u8; 640 * 480 * 3],
    };
    assert!(matches!(
        encode_camd_debug_frame(&oversized_frame),
        Err(IpcError::PayloadTooLarge { .. })
    ));
    Ok(())
}

proptest! {
    #[test]
    fn decode_never_panics_on_arbitrary_bytes(raw in prop::collection::vec(any::<u8>(), 0..2048)) {
        let _ = decode_camd_debug_frame(&raw);
    }

    #[test]
    fn decode_rejects_all_oversized_slices(extra in 1_usize..256) {
        let oversized = vec![0_u8; MAX_CAMD_DEBUG_FRAME_BYTES + extra];
        let rejected = matches!(
            decode_camd_debug_frame(&oversized),
            Err(IpcError::PayloadTooLarge { .. })
        );
        prop_assert!(rejected);
    }
}
