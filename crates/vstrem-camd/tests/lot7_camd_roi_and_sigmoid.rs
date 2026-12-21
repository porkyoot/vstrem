//! Lot 7 TDD verification of `vstrem-camd` crop-to-frame ROI reprojection and continuous `ScoreActivation`.

use vstrem_camd::{
    landmarks::{LandmarkDecodeCtx, ScoreActivation, decode_mediapipe_landmarks},
    preprocess::FaceRoi,
};

fn build_centered_crop_landmarks(input_size: f32) -> Vec<f32> {
    let half = input_size * 0.5;
    let mut coords = vec![half; 468 * 3];
    coords[33 * 3] = input_size * 0.35;
    coords[33 * 3 + 1] = input_size * 0.40;
    coords[133 * 3] = input_size * 0.44;
    coords[133 * 3 + 1] = input_size * 0.40;
    coords[362 * 3] = input_size * 0.56;
    coords[362 * 3 + 1] = input_size * 0.40;
    coords[263 * 3] = input_size * 0.65;
    coords[263 * 3 + 1] = input_size * 0.40;
    coords[127 * 3] = input_size * 0.25;
    coords[127 * 3 + 1] = input_size * 0.40;
    coords[356 * 3] = input_size * 0.75;
    coords[356 * 3 + 1] = input_size * 0.40;
    coords[234 * 3] = input_size * 0.28;
    coords[234 * 3 + 1] = input_size * 0.50;
    coords[454 * 3] = input_size * 0.72;
    coords[454 * 3 + 1] = input_size * 0.50;
    coords[10 * 3 + 1] = input_size * 0.20;
    coords[151 * 3 + 1] = input_size * 0.28;
    coords[168 * 3 + 1] = input_size * 0.38;
    coords[6 * 3 + 1] = input_size * 0.43;
    coords[195 * 3 + 1] = input_size * 0.48;
    coords[2 * 3 + 1] = input_size * 0.54;
    coords[152 * 3 + 1] = input_size * 0.80;
    coords[3] = half;
    coords[4] = half;
    coords
}

#[test]
fn reprojects_crop_local_landmarks_into_full_frame_pose_and_next_roi() -> Result<(), String> {
    let coords = build_centered_crop_landmarks(256.0);
    let prev_roi = FaceRoi {
        x: 380,
        y: 220,
        width: 200,
        height: 200,
    };
    let (est, next_roi) = decode_mediapipe_landmarks(
        &coords,
        LandmarkDecodeCtx {
            presence_score: 3.0,
            score_activation: ScoreActivation::Logit,
            input_size: 256.0,
            frame_w: 640,
            frame_h: 480,
            roi: Some(prev_roi),
        },
    )
    .ok_or_else(|| "valid 468 landmarks must decode".to_owned())?;

    let translation = est.transform.w_axis.truncate();
    assert!(
        translation.x > 0.08 && translation.y < -0.05,
        "crop-centered face in bottom-right ROI must not collapse to frame center: pos={translation:?}"
    );
    let roi = next_roi.ok_or_else(|| "next_roi must be computed".to_owned())?;
    let center_horiz = roi.x + roi.width / 2;
    let center_vert = roi.y + roi.height / 2;
    assert!(
        center_horiz.abs_diff(480) <= 16 && center_vert.abs_diff(320) <= 16,
        "next_roi center ({center_horiz}, {center_vert}) must stay anchored on full-frame face (480, 320), roi={roi:?}"
    );
    Ok(())
}

#[test]
fn score_activation_eliminates_sigmoid_discontinuity_on_unit_interval() {
    // Logit 0.0 -> 0.5 (never 0.0!), Logit 0.5 -> ~0.62246 (never 0.5!), Logit 1.0 -> ~0.73106 (never 1.0!).
    let s0 = ScoreActivation::Logit.eval(0.0);
    let s_half = ScoreActivation::Logit.eval(0.5);
    let s1 = ScoreActivation::Logit.eval(1.0);
    let s_neg = ScoreActivation::Logit.eval(-0.001);
    assert!((s0 - 0.5).abs() < 1e-5, "logit(0) must be 0.5, got {s0}");
    assert!(
        (s0 - s_neg).abs() < 1e-3,
        "logit must be continuous across 0.0"
    );
    assert!((s_half - 0.622_459).abs() < 1e-4);
    assert!((s1 - 0.731_058).abs() < 1e-4);

    // Probability activation preserves [0..1] probabilities linearly and clamps outliers.
    assert!((ScoreActivation::Probability.eval(0.0)).abs() < 1e-6);
    assert!((ScoreActivation::Probability.eval(0.42) - 0.42).abs() < 1e-6);
    assert!((ScoreActivation::Probability.eval(1.5) - 1.0).abs() < 1e-6);
    assert!((ScoreActivation::Logit.eval(f32::NAN)).abs() < 1e-6);
}
