//! Stage camera state, 8 camera preset slots, and framing aspect ratios.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::primitives::FovDegrees;

/// Stage camera projection mode (`Perspective` vs `Orthographic`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum CameraProjection {
    /// Perspective projection with vertical FOV.
    #[default]
    Perspective,
    /// Orthographic projection preserving apparent size at target distance.
    Orthographic,
}

impl CameraProjection {
    /// Toggles between `Perspective` and `Orthographic` projection.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Perspective => Self::Orthographic,
            Self::Orthographic => Self::Perspective,
        }
    }
}

/// Canonical camera framing aspect ratio presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AspectRatioPreset {
    /// Ultrawide `21:9` cinema broadcast framing.
    Ultrawide21x9,
    /// Standard `16:9` widescreen broadcast framing.
    #[default]
    Widescreen16x9,
    /// Vertical `9:16` Shorts/vertical framing.
    Vertical9x16,
    /// Square `1:1` avatar framing.
    Square1x1,
    /// Classic `4:3` framing.
    Classic4x3,
}

impl AspectRatioPreset {
    /// Returns the floating-point width-to-height ratio for this preset.
    #[must_use]
    pub const fn ratio(self) -> f32 {
        match self {
            Self::Ultrawide21x9 => 21.0 / 9.0,
            Self::Widescreen16x9 => 16.0 / 9.0,
            Self::Vertical9x16 => 9.0 / 16.0,
            Self::Square1x1 => 1.0,
            Self::Classic4x3 => 4.0 / 3.0,
        }
    }
}

/// One of the 8 camera preset slots exposed by the floating Stage Dock, CLI, and OSC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CameraPresetSlot {
    /// Camera preset slot 1 (index 0).
    Slot1,
    /// Camera preset slot 2 (index 1).
    Slot2,
    /// Camera preset slot 3 (index 2).
    Slot3,
    /// Camera preset slot 4 (index 3).
    Slot4,
    /// Camera preset slot 5 (index 4).
    Slot5,
    /// Camera preset slot 6 (index 5).
    Slot6,
    /// Camera preset slot 7 (index 6).
    Slot7,
    /// Camera preset slot 8 (index 7).
    Slot8,
}

impl CameraPresetSlot {
    /// All 8 camera preset slots in canonical order.
    pub const ALL: [Self; 8] = [
        Self::Slot1,
        Self::Slot2,
        Self::Slot3,
        Self::Slot4,
        Self::Slot5,
        Self::Slot6,
        Self::Slot7,
        Self::Slot8,
    ];

    /// Returns the zero-based array index in `0..8`.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Slot1 => 0,
            Self::Slot2 => 1,
            Self::Slot3 => 2,
            Self::Slot4 => 3,
            Self::Slot5 => 4,
            Self::Slot6 => 5,
            Self::Slot7 => 6,
            Self::Slot8 => 7,
        }
    }
}

/// Saved orbit camera pose stored in a [`CameraPresetSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraPreset {
    /// Horizontal orbit yaw angle in radians.
    pub yaw_rad: f32,
    /// Vertical orbit pitch angle in radians.
    pub pitch_rad: f32,
    /// Orbit distance from `target` in meters.
    pub distance: f32,
    /// Look-at target point in world space.
    pub target: Vec3,
    /// Vertical field of view in degrees.
    pub fov: FovDegrees,
}

/// Spring velocity state for smooth camera preset transitions.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct CameraVelocity {
    /// Horizontal yaw angular velocity in rad/s.
    pub yaw_rad_s: f32,
    /// Vertical pitch angular velocity in rad/s.
    pub pitch_rad_s: f32,
    /// Orbit distance linear velocity in m/s.
    pub distance_m_s: f32,
    /// Focus target velocity in m/s.
    pub target_m_s: Vec3,
    /// Vertical FOV velocity in deg/s.
    pub fov_deg_s: f32,
}

/// Pure orbit camera and framing state for the 3D VRM stage.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StageCameraState {
    /// Current horizontal orbit yaw angle in radians.
    pub yaw_rad: f32,
    /// Current vertical orbit pitch angle in radians.
    pub pitch_rad: f32,
    /// Current orbit distance from `target` in meters.
    pub distance: f32,
    /// Current look-at target point in world space.
    pub target: Vec3,
    /// Current vertical field of view in degrees.
    pub fov: FovDegrees,
    /// Active camera projection mode (`Perspective` vs `Orthographic`).
    pub projection: CameraProjection,
    /// Active framing aspect ratio preset.
    pub aspect_ratio: AspectRatioPreset,
    /// Currently selected preset slot, if any.
    pub active_preset: Option<CameraPresetSlot>,
    /// Target camera pose during a spring-animated preset transition.
    pub transition_target: Option<CameraPreset>,
    /// Spring velocity for active preset transitions.
    pub velocity: CameraVelocity,
    /// 8 user-configurable camera preset slots.
    pub presets: [Option<CameraPreset>; 8],
}

impl StageCameraState {
    /// Returns the 4 default studio camera presets (`Bust`, `Close-Up`, `Full Body`, `Desk`)
    /// in slots `1..=4`, leaving slots `5..=8` empty for user assignment.
    #[must_use]
    pub const fn default_presets() -> [Option<CameraPreset>; 8] {
        const fn p(yaw: f32, pitch: f32, dist: f32, y: f32) -> CameraPreset {
            CameraPreset {
                yaw_rad: yaw,
                pitch_rad: pitch,
                distance: dist,
                target: Vec3::new(0.0, y, 0.0),
                fov: FovDegrees::DEFAULT,
            }
        }
        [
            Some(p(0.0, 0.0, 1.6, 1.35)),
            Some(p(0.0, 0.0, 0.85, 1.48)),
            Some(p(0.0, 0.0, 3.1, 0.95)),
            Some(p(0.18, 0.08, 1.9, 1.25)),
            None,
            None,
            None,
            None,
        ]
    }
}

impl Default for StageCameraState {
    fn default() -> Self {
        Self {
            yaw_rad: 0.0,
            pitch_rad: 0.0,
            distance: 1.6,
            target: Vec3::new(0.0, 1.35, 0.0),
            fov: FovDegrees::DEFAULT,
            projection: CameraProjection::Perspective,
            aspect_ratio: AspectRatioPreset::Widescreen16x9,
            active_preset: None,
            transition_target: None,
            velocity: CameraVelocity::default(),
            presets: Self::default_presets(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AspectRatioPreset, CameraPresetSlot, CameraProjection, StageCameraState};

    #[test]
    fn preset_slots_map_bijectively_to_indices() {
        for (expected, slot) in CameraPresetSlot::ALL.iter().enumerate() {
            assert_eq!(slot.index(), expected);
        }
        assert_eq!(
            CameraProjection::Perspective.toggle(),
            CameraProjection::Orthographic
        );
        assert_eq!(
            CameraProjection::Orthographic.toggle(),
            CameraProjection::Perspective
        );
        assert!((AspectRatioPreset::Ultrawide21x9.ratio() - (21.0 / 9.0)).abs() < 1e-6);
        assert!((AspectRatioPreset::Widescreen16x9.ratio() - (16.0 / 9.0)).abs() < 1e-6);
        assert!((AspectRatioPreset::Vertical9x16.ratio() - (9.0 / 16.0)).abs() < 1e-6);
        assert!((AspectRatioPreset::Square1x1.ratio() - 1.0).abs() < 1e-6);
        assert!((AspectRatioPreset::Classic4x3.ratio() - (4.0 / 3.0)).abs() < 1e-6);

        let cam = StageCameraState::default();
        assert!((cam.distance - 1.6).abs() < f32::EPSILON);
        assert_eq!(cam.projection, CameraProjection::Perspective);
        assert_eq!(cam.presets.len(), 8);
        assert!(cam.presets[0].is_some() && cam.presets[1].is_some());
        assert!(cam.presets[2].is_some() && cam.presets[3].is_some());
        assert!(cam.presets[4].is_none());
    }
}
