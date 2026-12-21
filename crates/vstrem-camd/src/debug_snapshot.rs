//! Filesystem writer for `--dump-debug` annotated PNG frame pairs (`frame_XXXX_{full,crop}.png`).

use std::fs;
use std::path::Path;

use crate::capture::RgbFrame;
use crate::debug_render::{render_crop_tensor_png, render_full_frame_png};
use crate::error::CamdError;
use crate::estimator::DebugInferenceSample;
use crate::preprocess::{CropSpec, TensorLayout};
use crate::preprocess_bilinear::crop_and_resize_tensor;

/// Writes `frame_XXXX_full.png` and `frame_XXXX_crop.png` into `dir` for a single debug frame.
///
/// # Errors
///
/// Returns [`CamdError::DebugIo`] if PNG encoding or filesystem writing fails.
pub fn write_debug_png_pair(
    dir: &Path,
    frame_idx: u64,
    frame: &RgbFrame,
    sample: Option<&DebugInferenceSample>,
) -> Result<(), CamdError> {
    let roi = sample.and_then(|s| s.roi_used.or(s.next_roi));
    let frame_pts = sample.map_or(&[][..], |s| s.frame_points.as_slice());
    let full_png = render_full_frame_png(frame, roi, frame_pts)?;
    let full_name = format!("frame_{frame_idx:04}_full.png");
    fs::write(dir.join(&full_name), full_png)
        .map_err(|e| CamdError::DebugIo(format!("write {full_name}: {e}")))?;

    let crop_png = if let Some(s) = sample
        && !s.input_tensor.is_empty()
    {
        render_crop_tensor_png(
            &s.input_tensor,
            s.input_size,
            s.input_layout,
            &s.local_points,
        )?
    } else {
        let fallback = crop_and_resize_tensor(
            &frame.rgb,
            CropSpec {
                src_w: frame.width,
                src_h: frame.height,
                roi,
                target_size: 256,
                layout: TensorLayout::Nhwc,
            },
        );
        render_crop_tensor_png(&fallback, 256, TensorLayout::Nhwc, &[])?
    };
    let crop_name = format!("frame_{frame_idx:04}_crop.png");
    fs::write(dir.join(&crop_name), crop_png)
        .map_err(|e| CamdError::DebugIo(format!("write {crop_name}: {e}")))
}

#[cfg(test)]
mod tests {
    use super::write_debug_png_pair;
    use crate::capture::RgbFrame;
    use crate::error::CamdError;

    #[test]
    fn writes_valid_full_and_crop_png_files() -> Result<(), CamdError> {
        let dir = std::env::temp_dir().join(format!("vstrem_snap_unit_{}", std::process::id()));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| CamdError::DebugIo(e.to_string()))?;
        }
        std::fs::create_dir_all(&dir).map_err(|e| CamdError::DebugIo(e.to_string()))?;
        let frame = RgbFrame {
            width: 8,
            height: 8,
            rgb: vec![64_u8; 8 * 8 * 3],
            timestamp_ms: 0,
        };
        write_debug_png_pair(&dir, 1, &frame, None)?;
        assert!(dir.join("frame_0001_full.png").is_file());
        assert!(dir.join("frame_0001_crop.png").is_file());
        std::fs::remove_dir_all(&dir).map_err(|e| CamdError::DebugIo(e.to_string()))?;
        Ok(())
    }
}
