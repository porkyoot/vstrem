//! Autonomous UI organisms (`StudioNavRail`, `FloatingToolbar`, `TonalInspectorCard`, `LivePiPMonitorFrame`, spatial/color/curve editors).

use serde::{Deserialize, Serialize};
use vstrem_domain::{PipAnchorCorner, RailShellState, SphericalDirection, UnitFloat};
use vstrem_i18n::{AmbianceI18nKey, FaceI18nKey, I18nKey, PropsFxI18nKey};
use vstrem_tokens::{LabColor, SpringSpec};

use super::atoms::IconButton;
use super::roles::{IconGlyph, InteractionState, WidgetId};

/// Far-left persistent M3 Navigation Rail (`88px` width).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StudioNavRail {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Global shell state (active route, virtual camera toggle, inspector collapse, theme).
    pub shell: RailShellState,
}

/// Elevated pill toolbar (`64px` height/thickness) floating over the 3D stage.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FloatingToolbar {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible landmark label key.
    pub label: I18nKey,
    /// `true` for horizontal pill, `false` for vertical edge pill.
    pub horizontal: bool,
    /// Action icon buttons (`>= 56px` hit targets inside a `64px` pill).
    pub items: Vec<IconButton>,
}

/// Draggable Live Stream Picture-in-Picture (`PiP`) Monitor frame (`20px` radius).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LivePiPMonitorFrame {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Docked corner of the stage workspace.
    pub anchor: PipAnchorCorner,
    /// Live broadcast frame rate.
    pub fps: u16,
    /// Whether the live `PipeWire` `DMA-BUF` stream is active.
    pub active: bool,
}

/// Size/chrome variant of [`OrbitalDirectionSphere`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum OrbitalSphereVariant {
    /// Full organism with Azimuth/Elevation monospace pills.
    #[default]
    Full,
    /// Compact `80x80` twin sphere without readout pills for floating HUD pods.
    Mini,
}

/// Orbital XY 3D Direction Sphere organism with optional Azimuth/Elevation monospace pills.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OrbitalDirectionSphere {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible role/title label key.
    pub label: I18nKey,
    /// Shared spherical direction `(azimuth_rad, elevation_rad)`.
    pub direction: SphericalDirection,
    /// Visual/size variant (`Full` vs `Mini` `80x80`).
    #[serde(default)]
    pub variant: OrbitalSphereVariant,
    /// Optional subtle contextual corner icon (`Wind` / `Light`) rendered inside `Mini`.
    #[serde(default)]
    pub icon: Option<IconGlyph>,
    /// Optional concentric rotary arc slider value `[0.0, 1.0]` around `Mini` spheres (`screen-01`).
    #[serde(default)]
    pub rotary_value: Option<UnitFloat>,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Size/chrome variant of [`CielabRadialColorPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum CielabPickerVariant {
    /// Full card with Live/Staged comparison swatch and `L* a* b* #HEX` pills.
    #[default]
    Full,
    /// Compact `80x80` twin radial picker without swatch or readout pills.
    Compact,
}

/// Perceptual CIELAB Radial Color Picker (outer rotary `L*` ring + inner `a*b*` disc).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CielabRadialColorPicker {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Current live CIELAB color.
    pub live_color: LabColor,
    /// Current staged CIELAB color.
    pub staged_color: LabColor,
    /// Visual/size variant (`Full` vs `Compact` `80x80`).
    #[serde(default)]
    pub variant: CielabPickerVariant,
    /// Current interaction state.
    pub state: InteractionState,
}

/// M3 Spring & Speed Curve Editor organism (`Base03` grid, Cyan curve, Magenta tangent handles).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringSpeedCurveEditor {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible label key.
    pub label: I18nKey,
    /// Spring-damper parameters from `vstrem-tokens`.
    pub spring: SpringSpec,
    /// Current interaction state.
    pub state: InteractionState,
}

/// Active 3D overlay visualization mode inside [`StageViewportSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StageOverlayMode {
    /// Direct on-air 3D broadcast stage (`screen-01`).
    #[default]
    DirectOnAir,
    /// Graduated 3D turntable pedestal (`screen-02`).
    TurntablePedestal,
    /// X-Ray VRM armature skeleton overlay (`screen-03`).
    XraySkeleton,
    /// 3D spherical rotation / translation bone gizmo (`screen-04`).
    SphericalBoneGizmo,
    /// Articulated `SpringBone` capsules & colliders (`screen-05`).
    SpringBoneCapsules,
    /// 16:9 Live webcam feed with 3D wireframe face mesh & pupil vectors (`screen-06`).
    FaceCameraMesh,
    /// Close-up 3D face preview with eye-convergence target reticle (`screen-07`).
    FaceCloseUpGaze,
    /// Close-up 3D face preview playing expression transition loop (`screen-08`).
    FaceTransitionPreview,
    /// 3D avatar with animated airflow wind streamlines (`screen-09`).
    WindStreamlines,
    /// 3D avatar lit by staged CIELAB light with incoming light-ray gizmo (`screen-10`).
    CielabLightRay,
    /// Zoomed upper-body `MToon` shader rim tip & shadow preview (`screen-11`).
    MToonRimPreview,
    /// Combined 3D Move + Scale Gizmo on highlighted Magenta bone socket (`screen-12`).
    PropBoneGizmo,
    /// Glowing wireframe emitter volume gizmo spawning live particles (`screen-13`).
    ParticleEmitterVolume,
}

impl StageOverlayMode {
    /// Complete table mapping each [`StageOverlayMode`] to its localized Fluent key.
    pub const LABEL_TABLE: &[(Self, I18nKey)] = &[
        (
            Self::DirectOnAir,
            I18nKey::Page(vstrem_i18n::PageI18nKey::StageOverlayDirect),
        ),
        (
            Self::TurntablePedestal,
            I18nKey::Page(vstrem_i18n::PageI18nKey::StageOverlayPedestal),
        ),
        (
            Self::XraySkeleton,
            I18nKey::Page(vstrem_i18n::PageI18nKey::StageOverlayXraySkeleton),
        ),
        (
            Self::SphericalBoneGizmo,
            I18nKey::Page(vstrem_i18n::PageI18nKey::StageOverlayBoneGizmo),
        ),
        (
            Self::SpringBoneCapsules,
            I18nKey::Page(vstrem_i18n::PageI18nKey::StageOverlaySpringCapsules),
        ),
        (
            Self::FaceCameraMesh,
            I18nKey::Face(FaceI18nKey::StageOverlayFaceMesh),
        ),
        (
            Self::FaceCloseUpGaze,
            I18nKey::Face(FaceI18nKey::StageOverlayFaceGaze),
        ),
        (
            Self::FaceTransitionPreview,
            I18nKey::Face(FaceI18nKey::StageOverlayFaceSpring),
        ),
        (
            Self::WindStreamlines,
            I18nKey::Ambiance(AmbianceI18nKey::StageOverlayWindStream),
        ),
        (
            Self::CielabLightRay,
            I18nKey::Ambiance(AmbianceI18nKey::StageOverlayLightRay),
        ),
        (
            Self::MToonRimPreview,
            I18nKey::Ambiance(AmbianceI18nKey::StageOverlayMToonRim),
        ),
        (
            Self::PropBoneGizmo,
            I18nKey::PropsFx(PropsFxI18nKey::StageOverlayPropGizmo),
        ),
        (
            Self::ParticleEmitterVolume,
            I18nKey::PropsFx(PropsFxI18nKey::StageOverlayParticleEmitter),
        ),
    ];

    /// Returns the localized Fluent label key describing this 3D overlay mode.
    #[must_use]
    pub fn label(self) -> I18nKey {
        Self::LABEL_TABLE
            .iter()
            .find_map(|(m, k)| if *m == self { Some(*k) } else { None })
            .unwrap_or(I18nKey::Page(vstrem_i18n::PageI18nKey::StageOverlayDirect))
    }
}

/// Center 3D stage viewport slot rendering alpha checkerboard, Cyan aspect-ratio brackets, and 3D overlay badge.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StageViewportSlot {
    /// Stable widget identifier.
    pub id: WidgetId,
    /// Accessible role label key.
    pub label: I18nKey,
    /// Active aspect ratio `(width / height)` for the Cyan crop brackets (e.g. `16.0 / 9.0`).
    pub aspect_ratio: f32,
    /// Active 3D overlay visualization mode requested by the current screen.
    pub overlay_mode: StageOverlayMode,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::StageOverlayMode;

    #[test]
    fn stage_overlay_mode_maps_to_distinct_i18n_keys() {
        assert_eq!(StageOverlayMode::LABEL_TABLE.len(), 13);
        let mut seen = BTreeSet::new();
        for &(mode, expected) in StageOverlayMode::LABEL_TABLE {
            assert_eq!(mode.label(), expected);
            assert!(seen.insert(expected));
        }
    }
}
