//! TDD tests for ONNX tensor introspection, planar/interleaved layout detection,
//! `[0..1]` vs `[0..input_size]` coordinate auto-scaling, 468/478 landmarks, and `presence_to_confidence`.

use vstrem_camd::landmarks::{LandmarkDecodeCtx, decode_mediapipe_landmarks_with_shape};
use vstrem_camd::onnx_format::{
    CoordScale, LandmarkLayout, ScoreKind, compute_tensor_stats, detect_landmark_layout,
    normalize_landmark_tensor, presence_to_confidence,
};

fn build_interleaved_face(count: usize, scale: f32) -> Vec<f32> {
    let mut coords = vec![0.5 * scale; count * 3];
    coords[33 * 3] = 0.35 * scale;
    coords[33 * 3 + 1] = 0.40 * scale;
    coords[263 * 3] = 0.65 * scale;
    coords[263 * 3 + 1] = 0.40 * scale;
    coords[10 * 3 + 1] = 0.20 * scale;
    coords[152 * 3 + 1] = 0.80 * scale;
    coords[3] = 0.50 * scale;
    coords[4] = 0.50 * scale;
    coords[13 * 3 + 1] = 0.60 * scale;
    coords[14 * 3 + 1] = 0.72 * scale;
    coords
}

fn interleaved_to_planar(interleaved: &[f32], count: usize) -> Vec<f32> {
    let mut planar = vec![0.0_f32; count * 3];
    for i in 0..count {
        planar[i] = interleaved[i * 3];
        planar[count + i] = interleaved[i * 3 + 1];
        planar[count * 2 + i] = interleaved[i * 3 + 2];
    }
    planar
}

#[test]
fn computes_tensor_stats_ignoring_non_finite_values() {
    let stats = compute_tensor_stats(&[1.0, 3.0, f32::NAN, f32::INFINITY, -1.0]);
    assert!((stats.min - (-1.0)).abs() < 1e-6);
    assert!((stats.max - 3.0).abs() < 1e-6);
    assert!((stats.mean - 1.0).abs() < 1e-6);
    assert_eq!(stats.non_finite_count, 2);

    let empty = compute_tensor_stats(&[]);
    assert_eq!(empty.non_finite_count, 0);
    assert!(empty.min.abs() < 1e-6 && empty.max.abs() < 1e-6);
}

#[test]
fn detects_interleaved_and_planar_468_and_478_layouts() {
    assert_eq!(
        detect_landmark_layout(&[1, 468, 3], 468 * 3),
        Some((LandmarkLayout::Interleaved, 468))
    );
    assert_eq!(
        detect_landmark_layout(&[1, 1404], 468 * 3),
        Some((LandmarkLayout::Interleaved, 468))
    );
    assert_eq!(
        detect_landmark_layout(&[1, 478, 3], 478 * 3),
        Some((LandmarkLayout::Interleaved, 478))
    );
    assert_eq!(
        detect_landmark_layout(&[1, 3, 468], 468 * 3),
        Some((LandmarkLayout::Planar, 468))
    );
    assert_eq!(
        detect_landmark_layout(&[1, 3, 478], 478 * 3),
        Some((LandmarkLayout::Planar, 478))
    );
    assert_eq!(detect_landmark_layout(&[1, 10, 3], 30), None);
}

#[test]
fn normalizes_pixel_and_unit_scale_and_planar_layouts_equivalently() -> Result<(), String> {
    let px_468 = build_interleaved_face(468, 256.0);
    let unit_468 = build_interleaved_face(468, 1.0);
    let planar_478 = interleaved_to_planar(&build_interleaved_face(478, 192.0), 478);

    let norm_px = normalize_landmark_tensor(&px_468, &[1, 468, 3], 256.0)
        .ok_or_else(|| "px 468 must normalize".to_owned())?;
    let norm_unit = normalize_landmark_tensor(&unit_468, &[1, 1404], 256.0)
        .ok_or_else(|| "unit 468 must normalize".to_owned())?;
    let norm_planar = normalize_landmark_tensor(&planar_478, &[1, 3, 478], 192.0)
        .ok_or_else(|| "planar 478 must normalize".to_owned())?;

    assert_eq!(norm_px.coord_scale, CoordScale::Pixels);
    assert_eq!(norm_unit.coord_scale, CoordScale::Normalized);
    assert_eq!(norm_planar.coord_scale, CoordScale::Pixels);
    assert_eq!(norm_planar.landmark_layout, LandmarkLayout::Planar);
    assert_eq!(norm_planar.points.len(), 478);

    for idx in [1, 10, 33, 152, 263] {
        assert!((norm_px.points[idx] - norm_unit.points[idx]).length() < 1e-5);
        assert!((norm_px.points[idx] - norm_planar.points[idx]).length() < 1e-5);
    }

    let ctx = LandmarkDecodeCtx {
        presence_score: 2.0,
        score_activation: ScoreKind::Logit,
        input_size: 256.0,
        frame_w: 640,
        frame_h: 480,
        roi: None,
    };
    let dec_px = decode_mediapipe_landmarks_with_shape(&px_468, &[1, 468, 3], ctx)
        .ok_or_else(|| "px decode".to_owned())?;
    let dec_unit = decode_mediapipe_landmarks_with_shape(&unit_468, &[1, 1404], ctx)
        .ok_or_else(|| "unit decode".to_owned())?;
    assert!(
        (dec_px.estimate.transform.w_axis - dec_unit.estimate.transform.w_axis).length() < 1e-5
    );
    assert_eq!(dec_unit.coord_scale, CoordScale::Normalized);
    Ok(())
}

#[test]
fn presence_to_confidence_is_smooth_across_zero_for_logits() {
    let neg = presence_to_confidence(-0.001, ScoreKind::Logit);
    let zero = presence_to_confidence(0.0, ScoreKind::Logit);
    let pos = presence_to_confidence(0.001, ScoreKind::Logit);
    assert!((zero - 0.5).abs() < 1e-6);
    assert!((zero - neg).abs() < 1e-3);
    assert!((pos - zero).abs() < 1e-3);
    assert!((presence_to_confidence(0.75, ScoreKind::Probability) - 0.75).abs() < 1e-6);
    assert!(presence_to_confidence(f32::NAN, ScoreKind::Logit).abs() < 1e-6);
}
