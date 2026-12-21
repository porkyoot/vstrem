//! TDD verification of V4L2 `bytesused` payload slicing and decoded `RGB8` length checks.

#![cfg(feature = "video-capture")]

use vstrem_adapters::input::v4l2_capture::{decode_v4l2_pixels, slice_v4l2_payload};

#[test]
fn slice_v4l2_payload_rejects_empty_and_truncates_to_bytesused() -> Result<(), String> {
    let buf = [1_u8, 2, 3, 4, 5, 6];
    assert!(slice_v4l2_payload(&buf, 0).is_err());

    let trimmed = slice_v4l2_payload(&buf, 4).map_err(|e| e.to_string())?;
    assert_eq!(trimmed, &[1, 2, 3, 4]);

    let clamped = slice_v4l2_payload(&buf, 99).map_err(|e| e.to_string())?;
    assert_eq!(clamped, &buf);

    assert!(slice_v4l2_payload(&[], 4).is_err());
    Ok(())
}

#[test]
fn decode_v4l2_pixels_rejects_mismatched_decoded_lengths() -> Result<(), String> {
    // Truncated YUYV: 4 bytes only yields 2 pixels (6 RGB bytes), not 4x1 (12 RGB bytes).
    assert!(decode_v4l2_pixels(&[128, 128, 128, 128], 4, 1, *b"YUYV").is_err());

    // Truncated YU12: too short for 2x2 -> must error instead of returning empty Vec.
    assert!(decode_v4l2_pixels(&[128, 128, 128, 128], 2, 2, *b"YU12").is_err());

    // Truncated or oversized RGB3 must error.
    assert!(decode_v4l2_pixels(&[10, 20, 30], 2, 1, *b"RGB3").is_err());
    assert!(decode_v4l2_pixels(&[10, 20, 30, 40, 50, 60, 70, 80, 90], 2, 1, *b"RGB3").is_err());

    // Zero dimensions must error.
    assert!(decode_v4l2_pixels(&[], 0, 2, *b"RGB3").is_err());

    // Valid exact-length payloads succeed.
    let rgb =
        decode_v4l2_pixels(&[10, 20, 30, 40, 50, 60], 2, 1, *b"RGB3").map_err(|e| e.to_string())?;
    assert_eq!(rgb.len(), 6);
    Ok(())
}
