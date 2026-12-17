//! Pure aspect-ratio-preserving viewport and Solarized stage clear helpers for `--preview-window`.

use vstrem_tokens::TelemetryTokens;

/// Pixel viewport rectangle `(x, y, width, height)` for aspect-preserving preview blitting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportRect {
    /// Left offset in physical surface pixels.
    pub x: f32,
    /// Top offset in physical surface pixels.
    pub y: f32,
    /// Viewport width in physical surface pixels.
    pub width: f32,
    /// Viewport height in physical surface pixels.
    pub height: f32,
}

/// Computes the largest centered viewport inside `(surface_w, surface_h)` that preserves
/// the `(src_w, src_h)` offscreen aspect ratio without stretching.
#[must_use]
pub fn compute_aspect_viewport(
    surface_w: u32,
    surface_h: u32,
    src_w: u32,
    src_h: u32,
) -> ViewportRect {
    let sw = f32::from(u16::try_from(surface_w.max(1)).unwrap_or(u16::MAX));
    let sh = f32::from(u16::try_from(surface_h.max(1)).unwrap_or(u16::MAX));
    let ow = f32::from(u16::try_from(src_w.max(1)).unwrap_or(u16::MAX));
    let oh = f32::from(u16::try_from(src_h.max(1)).unwrap_or(u16::MAX));
    let src_aspect = ow / oh;
    if sw / sh > src_aspect {
        let width = (sh * src_aspect).min(sw);
        ViewportRect {
            x: (sw - width) * 0.5,
            y: 0.0,
            width,
            height: sh,
        }
    } else {
        let height = (sw / src_aspect).min(sh);
        ViewportRect {
            x: 0.0,
            y: (sh - height) * 0.5,
            width: sw,
            height,
        }
    }
}

/// Computes a bottom-right `16:9` Picture-in-Picture viewport for the face-tracking camera preview.
#[must_use]
pub fn compute_pip_viewport(surface_w: u32, surface_h: u32) -> ViewportRect {
    let sw = f32::from(u16::try_from(surface_w.max(1)).unwrap_or(u16::MAX));
    let sh = f32::from(u16::try_from(surface_h.max(1)).unwrap_or(u16::MAX));
    let margin = 16.0_f32.min(sw * 0.05).min(sh * 0.05);
    let max_w = margin.mul_add(-2.0, sw).max(1.0);
    let width = (sw * 0.24).clamp(160.0, 360.0).min(max_w);
    let height = (width * 9.0 / 16.0).min(margin.mul_add(-2.0, sh).max(1.0));
    ViewportRect {
        x: (sw - width - margin).max(0.0),
        y: (sh - height - margin).max(0.0),
        width,
        height,
    }
}

/// Returns the Solarized Dark CIELAB-derived stage background clear color for `wgpu`.
#[must_use]
pub fn solarized_stage_clear_color() -> wgpu::Color {
    let bg_lin = TelemetryTokens::solarized_dark()
        .background
        .to_linear_srgb();
    wgpu::Color {
        r: f64::from(bg_lin.r),
        g: f64::from(bg_lin.g),
        b: f64::from(bg_lin.b),
        a: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::{compute_aspect_viewport, compute_pip_viewport, solarized_stage_clear_color};

    #[test]
    fn preserves_aspect_ratio_for_portrait_and_ultrawide_windows() {
        let portrait = compute_aspect_viewport(600, 1000, 1280, 720);
        assert!(portrait.x.abs() < 1e-3);
        assert!(portrait.y > 300.0);
        assert!(((portrait.width / portrait.height) - (16.0 / 9.0)).abs() < 1e-3);

        let wide = compute_aspect_viewport(2560, 1080, 1280, 720);
        assert!(wide.y.abs() < 1e-3);
        assert!(wide.x > 300.0);
        assert!(((wide.width / wide.height) - (16.0 / 9.0)).abs() < 1e-3);

        let pip = compute_pip_viewport(1280, 720);
        assert!(pip.x > 900.0 && pip.y > 500.0);
        assert!(((pip.width / pip.height) - (16.0 / 9.0)).abs() < 1e-3);

        let clear = solarized_stage_clear_color();
        assert!((clear.a - 1.0).abs() < f64::EPSILON);
    }
}
