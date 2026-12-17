//! Fixed-capacity pure frame-time ring buffer computing rolling FPS and frame-time averages.

/// Fixed-capacity pure ring buffer computing rolling frame-time and FPS averages.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameMetricsRing {
    samples_ms: Vec<f32>,
    capacity: usize,
    cursor: usize,
}

impl FrameMetricsRing {
    /// Creates a new ring buffer with `capacity` clamped to at least `1`.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        Self {
            samples_ms: Vec::with_capacity(cap),
            capacity: cap,
            cursor: 0,
        }
    }

    /// Pushes a finite positive frame duration in milliseconds into the ring buffer.
    pub fn push(&mut self, frame_ms: f32) {
        if !frame_ms.is_finite() || frame_ms <= 0.0 {
            return;
        }
        if self.samples_ms.len() < self.capacity {
            self.samples_ms.push(frame_ms);
        } else {
            self.samples_ms[self.cursor] = frame_ms;
            self.cursor = (self.cursor + 1) % self.capacity;
        }
    }

    /// Returns the number of recorded samples.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.samples_ms.len()
    }

    /// Returns `true` when no frame samples have been recorded.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.samples_ms.is_empty()
    }

    /// Returns the recorded frame-time samples slice in ring storage order.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.samples_ms
    }

    /// Returns the rolling average frame duration in milliseconds (`0.0` when empty).
    #[must_use]
    pub fn average_frame_ms(&self) -> f32 {
        if self.samples_ms.is_empty() {
            return 0.0;
        }
        let sum: f32 = self.samples_ms.iter().copied().sum();
        let count = u16::try_from(self.samples_ms.len()).unwrap_or(u16::MAX);
        sum / f32::from(count)
    }

    /// Returns the rolling average FPS derived from [`Self::average_frame_ms`].
    #[must_use]
    pub fn average_fps(&self) -> f32 {
        let avg_ms = self.average_frame_ms();
        if avg_ms <= 0.0 { 0.0 } else { 1000.0 / avg_ms }
    }
}

#[cfg(test)]
mod tests {
    use super::FrameMetricsRing;

    #[test]
    fn computes_exact_rolling_averages_and_overwrites_oldest() {
        let mut ring = FrameMetricsRing::new(2);
        assert!(ring.is_empty());
        ring.push(10.0);
        assert!(!ring.is_empty());
        ring.push(30.0);
        assert_eq!(ring.len(), 2);
        assert!((ring.average_frame_ms() - 20.0).abs() < 1e-5);
        assert!((ring.average_fps() - 50.0).abs() < 1e-4);
        ring.push(50.0);
        assert!((ring.average_frame_ms() - 40.0).abs() < 1e-5);
        ring.push(70.0);
        assert!((ring.average_frame_ms() - 60.0).abs() < 1e-5);
        ring.push(90.0);
        assert!((ring.average_frame_ms() - 80.0).abs() < 1e-5);
    }
}
