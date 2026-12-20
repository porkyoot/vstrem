//! TDD RED -> GREEN verification of `AvatarBounds` extraction on synthetic VRMs and `Etoile5_VTuber.vrm`.

use std::path::Path;

use vstrem_vrm::{build_asymmetric_calibration_vrm, build_synthetic_vrm_glb, load_vrm_bytes};

#[test]
fn extracts_accurate_bind_pose_bounds_for_synthetic_and_calibration_vrms()
-> Result<(), Box<dyn std::error::Error>> {
    let synth = load_vrm_bytes(&build_synthetic_vrm_glb())?;
    let sb = synth
        .metadata
        .bounds
        .ok_or("expected bounds on synthetic VRM")?;
    assert!(sb.height() > 0.2 && sb.height().is_finite());
    assert!(sb.head_y >= sb.foot_y() && sb.head_y <= sb.top_y());

    let calib = load_vrm_bytes(&build_asymmetric_calibration_vrm())?;
    let cb = calib
        .metadata
        .bounds
        .ok_or("expected bounds on calibration VRM")?;
    assert!(cb.height() > 0.65 && cb.top_y() > 1.65 && cb.width() > 0.5);
    assert!(cb.head_y > cb.hips_y);
    Ok(())
}

#[test]
fn extracts_real_dimensions_and_humanoid_landmarks_from_etoile5_vrm()
-> Result<(), Box<dyn std::error::Error>> {
    let vrm_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../avatars/Etoile5_VTuber.vrm");
    if !vrm_path.exists() {
        return Ok(());
    }
    let bytes = std::fs::read(&vrm_path)?;
    let asset = load_vrm_bytes(&bytes)?;
    let bounds = asset
        .metadata
        .bounds
        .ok_or("expected computed AvatarBounds on Etoile5_VTuber.vrm")?;

    assert!(
        bounds.height() > 0.5 && bounds.height() < 4.0,
        "unexpected Etoile5 height: {}m (bounds={bounds:?})",
        bounds.height()
    );
    assert!(bounds.width() > 0.2 && bounds.depth() > 0.1);
    assert!(
        bounds.head_y > bounds.hips_y && bounds.hips_y > bounds.foot_y(),
        "expected foot < hips < head on Etoile5: {bounds:?}"
    );
    assert!(bounds.top_y() >= bounds.head_y);
    Ok(())
}
