//! 2-level studio navigation (6 destinations / 14 views), global rail state, and staging actions.

use serde::{Deserialize, Serialize};

/// Six primary destinations in the persistent far-left M3 Navigation Rail (`SITE.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum NavDestination {
    /// Destination 1 — Direct On-Air Stage & Director HUD (`screen-01`).
    #[default]
    Live,
    /// Destination 2 — Model Library, OSC/Kalman, Bone Offsets & `SpringBones` (`screen-02`..`05`).
    Avatar,
    /// Destination 3 — Camera Thresholds, Eyes/Blink & Transitions/Spring (`screen-06`..`08`).
    Face,
    /// Destination 4 — Studio Wind, CIELAB Lighting & `MToon` Shader (`screen-09`..`11`).
    Ambiance,
    /// Destination 5 — 3D Props Anchors & Compact Particle FX Creator (`screen-12`..`13`).
    PropsFx,
    /// Destination 6 — Linux Media Telemetry, OSC Ports & Full-Screen Kitty TUI (`screen-14`).
    System,
}

/// Sub-views of Destination 2 (`Avatar`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AvatarSubView {
    /// `screen-02-avatar-library` — VRM Models & Pedestal Preview.
    #[default]
    Library,
    /// `screen-03-avatar-osc-kalman` — OSC Tracking, Kalman Smoothing & X-Ray Debug.
    OscKalman,
    /// `screen-04-avatar-bone-offsets` — 3D Bone Rotation Offsets & Mirror Symmetry.
    BoneOffsets,
    /// `screen-05-avatar-spring-bones` — Dynamic `SpringBone` Physics Groups.
    SpringBones,
}

/// Sub-views of Destination 3 (`Face`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum FaceSubView {
    /// `screen-06-face-camera-thresholds` — Camera Mesh Debug, Calibration & Ghost Thresholds.
    #[default]
    CameraThresholds,
    /// `screen-07-face-eyes-blink` — Eye Gaze, Auto-Blink & VRM Blendshapes.
    EyesBlink,
    /// `screen-08-face-transitions-spring` — Dynamic Expression Transitions & Spring Curve.
    TransitionsSpring,
}

/// Sub-views of Destination 4 (`Ambiance`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AmbianceSubView {
    /// `screen-09-ambiance-wind` — Studio Wind, Turbulence & Gust Sandbox.
    #[default]
    Wind,
    /// `screen-10-ambiance-cielab-lighting` — Dynamic CIELAB Lighting & Scene Intensity.
    CielabLighting,
    /// `screen-11-ambiance-mtoon-shader` — `MToon` Shader, Sharp Rim Tip, Shadows & Emission.
    MToonShader,
}

/// Sub-views of Destination 5 (`Props & FX`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PropsFxSubView {
    /// `screen-12-props-anchors` — 3D Props Library, VRM Bone Attachment & Move/Scale.
    #[default]
    PropsAnchors,
    /// `screen-13-particle-fx-creator` — Compact Unity-Style Particle FX Synthesizer.
    ParticleFxCreator,
}

/// Exhaustive 2-level route covering all 14 logical screens in `SITE.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StudioRoute {
    /// `screen-01-live-studio`.
    #[default]
    LiveStudio,
    /// `screen-02`..`05`.
    Avatar(AvatarSubView),
    /// `screen-06`..`08`.
    Face(FaceSubView),
    /// `screen-09`..`11`.
    Ambiance(AmbianceSubView),
    /// `screen-12`..`13`.
    PropsFx(PropsFxSubView),
    /// `screen-14-system-telemetry-tui`.
    SystemTelemetryTui,
}

impl StudioRoute {
    /// All 14 canonical screens in `SITE.md` sitemap order.
    pub const ALL: [Self; 14] = [
        Self::LiveStudio,
        Self::Avatar(AvatarSubView::Library),
        Self::Avatar(AvatarSubView::OscKalman),
        Self::Avatar(AvatarSubView::BoneOffsets),
        Self::Avatar(AvatarSubView::SpringBones),
        Self::Face(FaceSubView::CameraThresholds),
        Self::Face(FaceSubView::EyesBlink),
        Self::Face(FaceSubView::TransitionsSpring),
        Self::Ambiance(AmbianceSubView::Wind),
        Self::Ambiance(AmbianceSubView::CielabLighting),
        Self::Ambiance(AmbianceSubView::MToonShader),
        Self::PropsFx(PropsFxSubView::PropsAnchors),
        Self::PropsFx(PropsFxSubView::ParticleFxCreator),
        Self::SystemTelemetryTui,
    ];

    /// Returns the top-level navigation rail destination owning this route.
    #[must_use]
    pub const fn destination(self) -> NavDestination {
        match self {
            Self::LiveStudio => NavDestination::Live,
            Self::Avatar(_) => NavDestination::Avatar,
            Self::Face(_) => NavDestination::Face,
            Self::Ambiance(_) => NavDestination::Ambiance,
            Self::PropsFx(_) => NavDestination::PropsFx,
            Self::SystemTelemetryTui => NavDestination::System,
        }
    }

    /// Returns the default route when selecting a top-level destination.
    #[must_use]
    pub const fn default_for(destination: NavDestination) -> Self {
        match destination {
            NavDestination::Live => Self::LiveStudio,
            NavDestination::Avatar => Self::Avatar(AvatarSubView::Library),
            NavDestination::Face => Self::Face(FaceSubView::CameraThresholds),
            NavDestination::Ambiance => Self::Ambiance(AmbianceSubView::Wind),
            NavDestination::PropsFx => Self::PropsFx(PropsFxSubView::PropsAnchors),
            NavDestination::System => Self::SystemTelemetryTui,
        }
    }

    /// Returns `true` when edits mutate `live` directly (`LiveStudio` only).
    #[must_use]
    pub const fn is_direct_live(self) -> bool {
        matches!(self, Self::LiveStudio)
    }

    /// Returns `true` when the right workspace renders a 3D stage (all views except `System`).
    #[must_use]
    pub const fn shows_3d_stage(self) -> bool {
        !matches!(self, Self::SystemTelemetryTui)
    }

    /// Returns `true` when the floating Live Stream `PiP` Monitor is shown (all staged views).
    #[must_use]
    pub const fn shows_live_pip(self) -> bool {
        !self.is_direct_live()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{NavDestination, StudioRoute};

    #[test]
    fn route_catalog_covers_14_unique_views_and_rules() {
        assert_eq!(StudioRoute::ALL.len(), 14);
        let destinations: BTreeSet<u8> = StudioRoute::ALL
            .iter()
            .map(|route| match route.destination() {
                NavDestination::Live => 0,
                NavDestination::Avatar => 1,
                NavDestination::Face => 2,
                NavDestination::Ambiance => 3,
                NavDestination::PropsFx => 4,
                NavDestination::System => 5,
            })
            .collect();
        assert_eq!(destinations.len(), 6);

        assert!(StudioRoute::LiveStudio.is_direct_live());
        assert!(!StudioRoute::LiveStudio.shows_live_pip());
        assert!(StudioRoute::LiveStudio.shows_3d_stage());

        assert!(!StudioRoute::SystemTelemetryTui.is_direct_live());
        assert!(StudioRoute::SystemTelemetryTui.shows_live_pip());
        assert!(!StudioRoute::SystemTelemetryTui.shows_3d_stage());

        for dest in [
            NavDestination::Live,
            NavDestination::Avatar,
            NavDestination::Face,
            NavDestination::Ambiance,
            NavDestination::PropsFx,
            NavDestination::System,
        ] {
            assert_eq!(StudioRoute::default_for(dest).destination(), dest);
        }
    }
}
