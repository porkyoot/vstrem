//! TDD tests for `--dump-debug <DIR>`, `model_io.json`, `trace.csv`, and annotated PNG snapshots.

use std::path::PathBuf;

use clap::Parser;
use glam::{Mat4, Vec3};
use vstrem_camd::capture::RgbFrame;
use vstrem_camd::cli::CamdArgs;
use vstrem_camd::debug_probe::{DebugFrameRecord, DebugProbe, TRACE_CSV_HEADER};
use vstrem_camd::debug_render::{render_crop_tensor_png, render_full_frame_png};
use vstrem_camd::error::CamdError;
use vstrem_camd::landmarks::RawFaceEstimate;
use vstrem_camd::onnx_format::ModelIoSummary;
use vstrem_camd::preprocess::{FaceRoi, TensorLayout};
use vstrem_camd::runner::run_camd;

fn unique_temp_dir(tag: &str) -> Result<PathBuf, CamdError> {
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("vstrem_camd_debug_{tag}_{pid}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| CamdError::DebugIo(e.to_string()))?;
    }
    Ok(dir)
}

#[tokio::test]
async fn synthetic_run_with_dump_debug_writes_json_csv_and_frame_1_pngs() -> Result<(), CamdError> {
    let dir = unique_temp_dir("synthetic")?;
    let dir_str = dir.to_string_lossy().into_owned();
    let args = CamdArgs::parse_from([
        "vstrem-camd",
        "--synthetic",
        "--fps",
        "120",
        "--max-frames",
        "3",
        "--dump-debug",
        &dir_str,
    ]);
    assert_eq!(args.dump_debug.as_deref(), Some(dir.as_path()));

    let stats = run_camd(&args).await?;
    assert_eq!(stats.frames_processed, 3);

    let model_io_raw = std::fs::read_to_string(dir.join("model_io.json"))
        .map_err(|e| CamdError::DebugIo(e.to_string()))?;
    let model_io: ModelIoSummary =
        serde_json::from_str(&model_io_raw).map_err(|e| CamdError::DebugIo(e.to_string()))?;
    assert_eq!(model_io.backend, "synthetic");

    let csv = std::fs::read_to_string(dir.join("trace.csv"))
        .map_err(|e| CamdError::DebugIo(e.to_string()))?;
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.first().copied(), Some(TRACE_CSV_HEADER));
    assert_eq!(lines.len(), 4);

    let full_png = std::fs::read(dir.join("frame_0001_full.png"))
        .map_err(|e| CamdError::DebugIo(e.to_string()))?;
    let crop_png = std::fs::read(dir.join("frame_0001_crop.png"))
        .map_err(|e| CamdError::DebugIo(e.to_string()))?;
    assert_eq!(&full_png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    assert_eq!(&crop_png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    assert!(!dir.join("frame_0002_full.png").exists());

    std::fs::remove_dir_all(&dir).map_err(|e| CamdError::DebugIo(e.to_string()))?;
    Ok(())
}

#[test]
fn probe_captures_scheduled_frames_and_first_low_confidence_frame_only() -> Result<(), CamdError> {
    let dir = unique_temp_dir("low_conf")?;
    let mut probe = DebugProbe::create(&dir, &ModelIoSummary::synthetic())?;
    let frame = RgbFrame {
        width: 16,
        height: 16,
        rgb: vec![32_u8; 16 * 16 * 3],
        timestamp_ms: 0,
    };

    for idx in [1_u64, 2, 7, 8, 15, 30] {
        let confidence = if idx == 7 || idx == 8 { 0.35 } else { 0.95 };
        let raw = RawFaceEstimate {
            transform: Mat4::IDENTITY,
            blendshapes: [0.0; 52],
            confidence,
        };
        probe.record(&DebugFrameRecord {
            frame_idx: idx,
            now_ms: idx * 33,
            capture_ms: 2,
            infer_ms: 5,
            frame: &frame,
            raw: Some(&raw),
            tracked: None,
            sample: None,
        })?;
    }

    assert!(dir.join("frame_0001_full.png").is_file());
    assert!(!dir.join("frame_0002_full.png").exists());
    assert!(dir.join("frame_0007_full.png").is_file());
    assert!(!dir.join("frame_0008_full.png").exists());
    assert!(dir.join("frame_0015_full.png").is_file());
    assert!(dir.join("frame_0030_full.png").is_file());

    std::fs::remove_dir_all(&dir).map_err(|e| CamdError::DebugIo(e.to_string()))?;
    Ok(())
}

#[test]
fn render_helpers_encode_annotated_full_and_crop_pngs() -> Result<(), CamdError> {
    let frame = RgbFrame {
        width: 32,
        height: 24,
        rgb: vec![16_u8; 32 * 24 * 3],
        timestamp_ms: 0,
    };
    let roi = FaceRoi {
        x: 4,
        y: 4,
        width: 16,
        height: 16,
    };
    let pts = [Vec3::new(0.5, 0.5, 0.0), Vec3::new(0.25, 0.25, 0.0)];
    let full = render_full_frame_png(&frame, Some(roi), &pts)?;
    assert_eq!(&full[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

    let nhwc = vec![0.5_f32; 8 * 8 * 3];
    let crop_nhwc = render_crop_tensor_png(&nhwc, 8, TensorLayout::Nhwc, &pts)?;
    assert_eq!(&crop_nhwc[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

    let nchw = vec![0.25_f32; 8 * 8 * 3];
    let crop_nchw = render_crop_tensor_png(&nchw, 8, TensorLayout::Nchw, &pts)?;
    assert_eq!(&crop_nchw[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    Ok(())
}
