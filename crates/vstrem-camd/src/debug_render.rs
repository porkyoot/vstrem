//! Pure Rust annotated PNG renderer for `--dump-debug` full-frame ROI and ONNX crop overlays.

use glam::Vec3;
use vstrem_adapters::encode_rgba_png;
use vstrem_tokens::{PaletteTokens, Srgb8, f32_to_u8_round, f32_to_u32_round_clamped};

use crate::capture::RgbFrame;
use crate::error::CamdError;
use crate::preprocess::{FaceRoi, TensorLayout};

struct DebugPalette {
    roi_yellow: Srgb8,
    landmark_cyan: Srgb8,
}

fn resolve_debug_palette() -> DebugPalette {
    PaletteTokens::embedded().map_or(
        DebugPalette {
            roi_yellow: Srgb8::new(181, 137, 0),
            landmark_cyan: Srgb8::new(42, 161, 152),
        },
        |tokens| DebugPalette {
            roi_yellow: tokens.solarized_dark.warning.to_srgb8(),
            landmark_cyan: tokens.solarized_dark.primary.to_srgb8(),
        },
    )
}

struct RgbaCanvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaCanvas {
    fn from_rgb8(width: u32, height: u32, rgb: &[u8]) -> Self {
        let count = usize::try_from(width)
            .unwrap_or(0)
            .saturating_mul(usize::try_from(height).unwrap_or(0));
        let mut pixels = vec![0_u8; count.saturating_mul(4)];
        for (idx, chunk) in rgb.as_chunks::<3>().0.iter().take(count).enumerate() {
            let dst = idx * 4;
            pixels[dst] = chunk[0];
            pixels[dst + 1] = chunk[1];
            pixels[dst + 2] = chunk[2];
            pixels[dst + 3] = 255;
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    fn from_tensor(tensor: &[f32], edge_px: u32, layout: TensorLayout) -> Self {
        let side = usize::try_from(edge_px).unwrap_or(0);
        let plane = side.saturating_mul(side);
        let mut pixels = vec![0_u8; plane.saturating_mul(4)];
        if tensor.len() < plane.saturating_mul(3) {
            return Self {
                width: edge_px,
                height: edge_px,
                pixels,
            };
        }
        for idx in 0..plane {
            let [r, g, b] = match layout {
                TensorLayout::Nchw => [tensor[idx], tensor[plane + idx], tensor[plane * 2 + idx]],
                TensorLayout::Nhwc => {
                    let base = idx * 3;
                    [tensor[base], tensor[base + 1], tensor[base + 2]]
                }
            };
            let dst = idx * 4;
            pixels[dst] = f32_to_u8_round(r.clamp(0.0, 1.0) * 255.0);
            pixels[dst + 1] = f32_to_u8_round(g.clamp(0.0, 1.0) * 255.0);
            pixels[dst + 2] = f32_to_u8_round(b.clamp(0.0, 1.0) * 255.0);
            pixels[dst + 3] = 255;
        }
        Self {
            width: edge_px,
            height: edge_px,
            pixels,
        }
    }

    fn plot(&mut self, x: u32, y: u32, color: Srgb8) {
        if x >= self.width || y >= self.height {
            return;
        }
        let w = usize::try_from(self.width).unwrap_or(0);
        let idx = (usize::try_from(y).unwrap_or(0) * w + usize::try_from(x).unwrap_or(0)) * 4;
        if idx + 3 < self.pixels.len() {
            self.pixels[idx] = color.r;
            self.pixels[idx + 1] = color.g;
            self.pixels[idx + 2] = color.b;
            self.pixels[idx + 3] = 255;
        }
    }

    fn draw_roi(&mut self, roi: FaceRoi, color: Srgb8) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        let x0 = roi.x.min(self.width - 1);
        let y0 = roi.y.min(self.height - 1);
        let x1 = roi.x.saturating_add(roi.width).min(self.width - 1);
        let y1 = roi.y.saturating_add(roi.height).min(self.height - 1);
        for x in x0..=x1 {
            self.plot(x, y0, color);
            self.plot(x, y1, color);
        }
        for y in y0..=y1 {
            self.plot(x0, y, color);
            self.plot(x1, y, color);
        }
    }

    fn draw_landmarks(&mut self, points: &[Vec3], color: Srgb8) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        let max_col = self.width - 1;
        let max_row = self.height - 1;
        let col_scale =
            f32::from(u16::try_from(max_col.min(u32::from(u16::MAX))).unwrap_or(u16::MAX));
        let row_scale =
            f32::from(u16::try_from(max_row.min(u32::from(u16::MAX))).unwrap_or(u16::MAX));
        for pt in points {
            if !pt.x.is_finite() || !pt.y.is_finite() {
                continue;
            }
            let cx = f32_to_u32_round_clamped(pt.x.clamp(0.0, 1.0) * col_scale, max_col);
            let cy = f32_to_u32_round_clamped(pt.y.clamp(0.0, 1.0) * row_scale, max_row);
            self.plot(cx, cy, color);
            self.plot(cx.saturating_sub(1), cy, color);
            self.plot(cx.saturating_add(1), cy, color);
            self.plot(cx, cy.saturating_sub(1), color);
            self.plot(cx, cy.saturating_add(1), color);
        }
    }

    fn encode_png(&self) -> Result<Vec<u8>, CamdError> {
        encode_rgba_png(self.width, self.height, &self.pixels).map_err(CamdError::DebugIo)
    }
}

/// Renders a full-frame `RGB8` image annotated with Solarized Yellow `FaceRoi` and Cyan landmarks.
///
/// # Errors
///
/// Returns [`CamdError::DebugIo`] if PNG encoding fails.
pub fn render_full_frame_png(
    frame: &RgbFrame,
    roi: Option<FaceRoi>,
    landmarks: &[Vec3],
) -> Result<Vec<u8>, CamdError> {
    let palette = resolve_debug_palette();
    let mut canvas = RgbaCanvas::from_rgb8(frame.width, frame.height, &frame.rgb);
    if let Some(box_roi) = roi {
        canvas.draw_roi(box_roi, palette.roi_yellow);
    }
    canvas.draw_landmarks(landmarks, palette.landmark_cyan);
    canvas.encode_png()
}

/// Reconstructs the square ONNX `[0.0, 1.0]` crop tensor into PNG with local Solarized Cyan landmarks.
///
/// # Errors
///
/// Returns [`CamdError::DebugIo`] if PNG encoding fails.
pub fn render_crop_tensor_png(
    tensor: &[f32],
    size: u32,
    layout: TensorLayout,
    local_landmarks: &[Vec3],
) -> Result<Vec<u8>, CamdError> {
    let palette = resolve_debug_palette();
    let mut canvas = RgbaCanvas::from_tensor(tensor, size, layout);
    canvas.draw_landmarks(local_landmarks, palette.landmark_cyan);
    canvas.encode_png()
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{render_crop_tensor_png, render_full_frame_png};
    use crate::capture::RgbFrame;
    use crate::error::CamdError;
    use crate::preprocess::{FaceRoi, TensorLayout};

    #[test]
    fn encodes_full_and_crop_pngs_with_roi_and_landmarks() -> Result<(), CamdError> {
        let frame = RgbFrame {
            width: 8,
            height: 8,
            rgb: vec![0_u8; 8 * 8 * 3],
            timestamp_ms: 0,
        };
        let roi = FaceRoi {
            x: 1,
            y: 1,
            width: 5,
            height: 5,
        };
        let full = render_full_frame_png(&frame, Some(roi), &[Vec3::new(0.5, 0.5, 0.0)])?;
        assert_eq!(&full[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

        let tensor = vec![0.5_f32; 4 * 4 * 3];
        let crop = render_crop_tensor_png(&tensor, 4, TensorLayout::Nchw, &[])?;
        assert_eq!(&crop[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        Ok(())
    }
}
