//! Cranial `FaceRoi` tracker with EMA smoothing, 2.5% deadband, and anatomical sanity gate.

use glam::{Vec2, Vec3};

use crate::preprocess::{SquareCrop, u32_to_f32};

/// Default minimum face detection confidence accepted by the sanity gate.
pub const DEFAULT_MIN_CONFIDENCE: f32 = 0.60;
const ROI_EMA_ALPHA: f32 = 0.18;
const ROI_DEADBAND_RATIO: f32 = 0.025;
const MAX_CONSECUTIVE_FAILURES: u32 = 3;
const ROI_MARGIN: f32 = 1.55;
const ROI_DOWNSHIFT_RATIO: f32 = 0.22;

const MIN_INTER_OCULAR_SPAN: f32 = 0.04;
const MAX_INTER_OCULAR_SPAN: f32 = 0.85;
const MIN_CRANIAL_HEIGHT: f32 = 1e-4;

/// Rigid upper/mid-skull landmarks used to compute the ROI (explicitly excludes chin `152`).
const CRANIAL_ROI_INDICES: [usize; 6] = [10, 127, 356, 234, 454, 2];

/// Required landmark indices validated for finiteness by [`is_anatomically_valid`].
const REQUIRED_VALID_INDICES: [usize; 14] = [
    2, 6, 10, 33, 127, 133, 151, 168, 195, 234, 263, 356, 362, 454,
];

/// Checks whether a landmark cloud and confidence score represent a plausible frontal/semi-frontal face.
#[must_use]
pub fn is_anatomically_valid(points: &[Vec3], confidence: f32, min_confidence: f32) -> bool {
    if !confidence.is_finite() || confidence < min_confidence {
        return false;
    }
    for idx in REQUIRED_VALID_INDICES {
        let Some(pt) = points.get(idx) else {
            return false;
        };
        if !pt.is_finite() {
            return false;
        }
    }
    let left_eye = Vec2::new(points[33].x, points[33].y);
    let right_eye = Vec2::new(points[263].x, points[263].y);
    if right_eye.x <= left_eye.x {
        return false;
    }
    let eye_span = (right_eye - left_eye).length();
    if !(MIN_INTER_OCULAR_SPAN..=MAX_INTER_OCULAR_SPAN).contains(&eye_span) {
        return false;
    }
    let forehead = Vec2::new(points[10].x, points[10].y);
    let nasal_spine = Vec2::new(points[2].x, points[2].y);
    let cranial_height = (nasal_spine - forehead).length();
    cranial_height > MIN_CRANIAL_HEIGHT
}

/// Computes an isotropic [`SquareCrop`] from rigid upper/mid-skull landmarks (no chin `152`).
#[must_use]
pub fn cranial_crop_from_landmarks(
    points: &[Vec3],
    frame_w: u32,
    frame_h: u32,
) -> Option<SquareCrop> {
    if frame_w == 0 || frame_h == 0 {
        return None;
    }
    let fw = u32_to_f32(frame_w);
    let fh = u32_to_f32(frame_h);
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for idx in CRANIAL_ROI_INDICES {
        let pt = points.get(idx)?;
        if !pt.is_finite() {
            return None;
        }
        let px = pt.x * fw;
        let py = pt.y * fh;
        min_x = min_x.min(px);
        min_y = min_y.min(py);
        max_x = max_x.max(px);
        max_y = max_y.max(py);
    }
    let span = (max_x - min_x).max(max_y - min_y);
    if !span.is_finite() || span <= 1e-4 {
        return None;
    }
    let max_side = fw.max(fh);
    let side_px = (span * ROI_MARGIN).clamp(16.0, max_side);
    let cx = f32::midpoint(min_x, max_x);
    let cy = span.mul_add(ROI_DOWNSHIFT_RATIO, f32::midpoint(min_y, max_y));
    Some(SquareCrop {
        x: side_px.mul_add(-0.5, cx),
        y: side_px.mul_add(-0.5, cy),
        side_px,
    })
}

/// Stateful ROI tracker applying deadband freezing, exponential smoothing, and failure-count reset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoiTracker {
    current: Option<SquareCrop>,
    consecutive_failures: u32,
    alpha: f32,
    deadband_ratio: f32,
}

impl Default for RoiTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl RoiTracker {
    /// Creates a new tracker in full-frame letterbox acquisition mode.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            current: None,
            consecutive_failures: 0,
            alpha: ROI_EMA_ALPHA,
            deadband_ratio: ROI_DEADBAND_RATIO,
        }
    }

    /// Returns the active [`SquareCrop`] for the next inference frame.
    #[must_use]
    pub fn active_crop(&self, frame_w: u32, frame_h: u32) -> SquareCrop {
        self.current
            .unwrap_or_else(|| SquareCrop::enclosing_letterbox(frame_w, frame_h))
    }

    /// Returns the currently tracked crop, or `None` when in full-frame acquisition mode.
    #[must_use]
    pub const fn current_crop(&self) -> Option<SquareCrop> {
        self.current
    }

    /// Returns how many consecutive frames have failed the sanity gate.
    #[must_use]
    pub const fn consecutive_failures(&self) -> u32 {
        self.consecutive_failures
    }

    /// Records a failed detection/sanity frame; resets to full-frame letterbox after 3 failures.
    pub const fn record_failure(&mut self) {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        if self.consecutive_failures >= MAX_CONSECUTIVE_FAILURES {
            self.current = None;
            self.consecutive_failures = 0;
        }
    }

    /// Updates the tracked crop from a validated landmark frame using deadband + EMA smoothing.
    pub fn update_from_valid(&mut self, points: &[Vec3], frame_w: u32, frame_h: u32) -> SquareCrop {
        self.consecutive_failures = 0;
        let Some(target) = cranial_crop_from_landmarks(points, frame_w, frame_h) else {
            return self.active_crop(frame_w, frame_h);
        };
        let next = match self.current {
            None => target,
            Some(prev) => smooth_crop(prev, target, self.alpha, self.deadband_ratio),
        };
        self.current = Some(next);
        next
    }
}

fn smooth_crop(
    prev: SquareCrop,
    target: SquareCrop,
    alpha: f32,
    deadband_ratio: f32,
) -> SquareCrop {
    let prev_center_h = prev.side_px.mul_add(0.5, prev.x);
    let prev_center_v = prev.side_px.mul_add(0.5, prev.y);
    let tgt_center_h = target.side_px.mul_add(0.5, target.x);
    let tgt_center_v = target.side_px.mul_add(0.5, target.y);

    let deadband = prev.side_px * deadband_ratio;
    let dx = (tgt_center_h - prev_center_h).abs();
    let dy = (tgt_center_v - prev_center_v).abs();
    let ds = (target.side_px - prev.side_px).abs();
    if dx < deadband && dy < deadband && ds < deadband {
        return prev;
    }

    let cx = alpha.mul_add(tgt_center_h - prev_center_h, prev_center_h);
    let cy = alpha.mul_add(tgt_center_v - prev_center_v, prev_center_v);
    let side_px = alpha.mul_add(target.side_px - prev.side_px, prev.side_px);
    SquareCrop {
        x: side_px.mul_add(-0.5, cx),
        y: side_px.mul_add(-0.5, cy),
        side_px,
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{RoiTracker, cranial_crop_from_landmarks, is_anatomically_valid};

    fn synthetic_face_points() -> Vec<Vec3> {
        let mut pts = vec![Vec3::new(0.5, 0.5, 0.0); 468];
        pts[10] = Vec3::new(0.50, 0.28, 0.0);
        pts[2] = Vec3::new(0.50, 0.52, 0.0);
        pts[33] = Vec3::new(0.40, 0.42, 0.0);
        pts[263] = Vec3::new(0.60, 0.42, 0.0);
        pts[127] = Vec3::new(0.32, 0.42, 0.0);
        pts[356] = Vec3::new(0.68, 0.42, 0.0);
        pts[234] = Vec3::new(0.34, 0.50, 0.0);
        pts[454] = Vec3::new(0.66, 0.50, 0.0);
        pts[152] = Vec3::new(0.50, 0.78, 0.0);
        pts
    }

    #[test]
    fn validates_geometry_ignores_chin_and_resets_after_three_failures() {
        let mut pts = synthetic_face_points();
        assert!(is_anatomically_valid(&pts, 0.80, 0.60));
        assert!(!is_anatomically_valid(&pts, 0.40, 0.60));
        let c1 = cranial_crop_from_landmarks(&pts, 640, 480);
        pts[152].y = 0.99;
        assert_eq!(c1, cranial_crop_from_landmarks(&pts, 640, 480));

        let mut tracker = RoiTracker::new();
        let _ = tracker.update_from_valid(&pts, 640, 480);
        tracker.record_failure();
        tracker.record_failure();
        assert!(tracker.current_crop().is_some());
        tracker.record_failure();
        assert!(tracker.current_crop().is_none());
        pts[263] = Vec3::new(0.35, 0.42, 0.0);
        assert!(!is_anatomically_valid(&pts, 0.90, 0.60));
    }
}
