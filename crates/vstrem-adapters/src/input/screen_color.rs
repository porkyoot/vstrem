//! Lightweight CPU dominant screen-color sampler (2–4 Hz) converting RGBA8 -> CIELAB `LabColor`.

use std::time::{Duration, Instant};

use vstrem_domain::AppEvent;
use vstrem_tokens::{LabColor, Srgb8};

/// Pure CPU downsampling average of an RGBA8 buffer converted into perceptual CIELAB [`LabColor`].
///
/// Samples every `stride_pixels` pixel (`>= 1`) to keep CPU cost negligible at 2–4 Hz.
#[must_use]
pub fn average_rgba_to_lab(rgba: &[u8], stride_pixels: usize) -> Option<LabColor> {
    let step = stride_pixels.max(1);
    let mut r_sum: u64 = 0;
    let mut g_sum: u64 = 0;
    let mut b_sum: u64 = 0;
    let mut count: u64 = 0;

    let (pixels, _) = rgba.as_chunks::<4>();
    for pixel in pixels.iter().step_by(step) {
        r_sum += u64::from(pixel[0]);
        g_sum += u64::from(pixel[1]);
        b_sum += u64::from(pixel[2]);
        count += 1;
    }
    if count == 0 {
        return None;
    }
    let r = u8::try_from(r_sum / count).unwrap_or(255);
    let g = u8::try_from(g_sum / count).unwrap_or(255);
    let b = u8::try_from(b_sum / count).unwrap_or(255);
    Some(LabColor::from_srgb8(Srgb8::new(r, g, b)))
}

/// Rate-limited (2–4 Hz) CPU screen-color sampler emitting [`AppEvent::SetScreenSample`].
#[derive(Debug)]
pub struct ScreenColorSampler {
    interval: Duration,
    last_sample: Option<Instant>,
}

impl ScreenColorSampler {
    /// Creates a new sampler running at `hz` clamped to `[1, 4]` Hz (default 3 Hz).
    #[must_use]
    pub fn new(hz: u8) -> Self {
        let clamped_hz = u64::from(hz.clamp(1, 4));
        Self {
            interval: Duration::from_millis(1000 / clamped_hz),
            last_sample: None,
        }
    }

    /// Samples `rgba_frame` if the rate-limit interval has elapsed, returning [`AppEvent::SetScreenSample`].
    pub fn sample_if_due(&mut self, rgba_frame: &[u8]) -> Option<AppEvent> {
        let now = Instant::now();
        if let Some(prev) = self.last_sample
            && now.duration_since(prev) < self.interval
        {
            return None;
        }
        self.last_sample = Some(now);
        average_rgba_to_lab(rgba_frame, 16).map(AppEvent::SetScreenSample)
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::AppEvent;

    use super::{ScreenColorSampler, average_rgba_to_lab};

    #[test]
    fn averages_rgba_buffer_to_cielab_and_respects_rate_limit() {
        assert!(average_rgba_to_lab(&[], 1).is_none());
        let solid_blue = [0_u8, 128, 255, 255].repeat(32);
        let lab = average_rgba_to_lab(&solid_blue, 4);
        assert!(lab.is_some());
        if let Some(c) = lab {
            assert!(c.b() < 0.0); // Blue has negative CIELAB b*
        }

        let mut sampler = ScreenColorSampler::new(3);
        let first = sampler.sample_if_due(&solid_blue);
        assert!(matches!(first, Some(AppEvent::SetScreenSample(_))));
        let immediate_second = sampler.sample_if_due(&solid_blue);
        assert!(immediate_second.is_none());
    }
}
