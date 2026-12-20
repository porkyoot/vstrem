//! Typed per-destination view-model sub-structs for [`super::StudioViewProps`].

use vstrem_domain::{
    AppState, ArkitBlendshape, CameraPresetSlot, PipeWireTransportMode, PropGizmoMode, PropSlot,
    ScreenColorSync, SphericalDirection, UnitFloat,
};

/// Maps a stage camera orbit distance `[0.6, 3.6]` meters to normalized vertical zoom `[0.0, 1.0]`.
#[must_use]
pub fn camera_distance_to_zoom_unit(distance: f32) -> UnitFloat {
    if !distance.is_finite() {
        return UnitFloat::clamped(0.5);
    }
    UnitFloat::clamped((3.6 - distance) / 3.0)
}

/// Maps a prop uniform scale `[0.25, 2.75]` to normalized slider `[0.0, 1.0]`.
#[must_use]
pub fn prop_scale_to_unit(scale: f32) -> UnitFloat {
    if !scale.is_finite() {
        return UnitFloat::clamped(0.3);
    }
    UnitFloat::clamped((scale - 0.25) / 2.5)
}

/// Typed `screen-01` Live Studio view-model (`camera` + `props` + `screen_sync`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveStudioViewProps {
    /// Active camera preset slot (`Slot1`..`Slot4` for `5102`..`5105`).
    pub active_camera_preset: Option<CameraPresetSlot>,
    /// Stage camera spherical orbit `(yaw, pitch)` (`5152`).
    pub camera_orbit: SphericalDirection,
    /// Normalized vertical camera zoom (`5153`).
    pub camera_zoom: UnitFloat,
    /// Live visibility of `[headphones, mic, glasses]` (`5111`..`5113`).
    pub visible_props: [bool; 3],
    /// Whether `ScreenColorSync` is active on air (`5134`).
    pub auto_screen_sync: bool,
}

impl LiveStudioViewProps {
    /// Projects `live` [`AppState`] onto [`LiveStudioViewProps`].
    #[must_use]
    pub fn from_live(live: &AppState) -> Self {
        Self {
            active_camera_preset: live.camera.active_preset,
            camera_orbit: SphericalDirection::new(live.camera.yaw_rad, live.camera.pitch_rad),
            camera_zoom: camera_distance_to_zoom_unit(live.camera.distance),
            visible_props: [
                live.props.is_visible("headphones"),
                live.props.is_visible("mic"),
                live.props.is_visible("glasses"),
            ],
            auto_screen_sync: !matches!(live.lighting.screen_sync, ScreenColorSync::Off),
        }
    }
}

/// Typed `screen-05` `SpringBoneGroup` view-model (`Hair`, `Ears`, `Cape`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringGroupViewProps {
    /// Selected group index (`0 = Hair`, `1 = Ears`, `2 = Cape`).
    pub selected_group: usize,
    /// Selected group stiffness (`5506`).
    pub stiffness: UnitFloat,
    /// Selected group damping (`5507`).
    pub damping: UnitFloat,
    /// Selected group gravity (`5508`).
    pub gravity: UnitFloat,
    /// Whether Studio Wind affects the selected group (`5509`).
    pub affected_by_wind: bool,
}

impl SpringGroupViewProps {
    /// Projects `staged` [`AppState`] onto [`SpringGroupViewProps`].
    #[must_use]
    pub fn from_staged(staged: &AppState) -> Self {
        let idx = staged.tracking_tuning.selected_spring_group.min(2);
        let group = staged
            .spring_groups
            .get(idx)
            .or_else(|| staged.spring_groups.first());
        Self {
            selected_group: idx,
            stiffness: group.map_or(staged.wind.spring_stiffness_scale, |g| g.stiffness),
            damping: group.map_or(staged.wind.spring_damping, |g| g.damping),
            gravity: group.map_or(staged.wind.gravity_scale, |g| g.gravity),
            affected_by_wind: group.map_or(staged.wind.enabled, |g| g.affected_by_wind),
        }
    }
}

/// Typed `screen-09` Studio Wind view-model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindViewProps {
    /// Master Studio Wind switch (`5903`).
    pub enabled: bool,
    /// Periodic gust pulses switch (`5907`).
    pub periodic_gusts: bool,
    /// Base wind strength (`5905` and `5131` Live rotary ring).
    pub base_strength: UnitFloat,
    /// Gust turbulence (`5906`).
    pub turbulence: UnitFloat,
    /// Gust peak impulse (`5908`).
    pub gust_peak: UnitFloat,
    /// Gust interval (`5909`).
    pub gust_interval: UnitFloat,
}

impl WindViewProps {
    /// Projects `staged` [`AppState`] wind onto [`WindViewProps`].
    #[must_use]
    pub const fn from_wind(w: &vstrem_domain::WindPhysicsState) -> Self {
        Self {
            enabled: w.enabled,
            periodic_gusts: w.periodic_gusts,
            base_strength: w.speed,
            turbulence: w.gust_strength,
            gust_peak: w.gust_peak,
            gust_interval: w.gust_interval,
        }
    }
}

/// Typed `screen-12` & `screen-13` Props & Particle FX view-model.
#[derive(Debug, Clone, PartialEq)]
pub struct PropsFxViewProps {
    /// Selected prop ID on `screen-12`.
    pub selected_prop_id: String,
    /// Visibility of `[glasses, headphones, mic, plushie]` thumbnails (`6203..6207`).
    pub visible_thumbs: [bool; 4],
    /// Active prop anchor slot (`6209`, `6210`).
    pub active_slot: PropSlot,
    /// Secondary bone-follow lag switch (`6213`).
    pub physics_lag: bool,
    /// Active prop 3D gizmo mode (`6214`).
    pub gizmo_mode: PropGizmoMode,
    /// Normalized uniform scale of active prop (`6218`).
    pub uniform_scale: UnitFloat,
    /// Local XYZ translation offset in meters of active prop (`6219`).
    pub local_offset_m: [f32; 3],
    /// Live active particle instance count (`6341`).
    pub active_particles: usize,
    /// Maximum particle entity budget (`6341`).
    pub max_particles: u16,
}

impl PropsFxViewProps {
    /// Projects `staged` [`AppState`] props and `stage_fx` onto [`PropsFxViewProps`].
    #[must_use]
    pub fn from_staged(staged: &AppState) -> Self {
        let active = staged.props.active_prop();
        Self {
            selected_prop_id: staged.props.selected_prop_id.clone(),
            visible_thumbs: [
                staged.props.is_visible("glasses"),
                staged.props.is_visible("headphones"),
                staged.props.is_visible("mic"),
                staged.props.is_visible("plushie"),
            ],
            active_slot: active.map_or(PropSlot::RightHand, |p| p.slot),
            physics_lag: staged.props.physics_lag,
            gizmo_mode: staged.props.gizmo_mode,
            uniform_scale: prop_scale_to_unit(active.map_or(1.0, |p| p.scale)),
            local_offset_m: active.map_or([0.0; 3], |p| p.local_offset.to_array()),
            active_particles: staged.stage_fx.active.len(),
            max_particles: staged.stage_fx.max_entities,
        }
    }
}

/// Typed `screen-14` System & Linux Media telemetry view-model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SystemTelemetryViewProps {
    /// Honest negotiated `PipeWire` frame transport (`DmaBuf`, `CpuShmRgba`, `Disconnected`).
    pub pipewire_mode: PipeWireTransportMode,
    /// Measured CPU/GPU frame time in milliseconds (`0.0` falls back to `1000 / fps`).
    pub frame_time_ms: f32,
    /// Number of non-zero tracked `ARKit` blendshapes (`0..=52`) currently active (`6421`).
    pub osc_active_params: u16,
}

impl SystemTelemetryViewProps {
    /// Projects `live` [`AppState`] onto [`SystemTelemetryViewProps`].
    #[must_use]
    pub fn from_live(live: &AppState) -> Self {
        let active_shapes = ArkitBlendshape::ALL
            .into_iter()
            .filter(|&s| live.expression.tracked_blendshapes.get(s).get() > 1e-4)
            .count();
        Self {
            pipewire_mode: PipeWireTransportMode::Disconnected,
            frame_time_ms: 0.0,
            osc_active_params: u16::try_from(active_shapes).unwrap_or(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{camera_distance_to_zoom_unit, prop_scale_to_unit};

    #[test]
    fn normalizes_camera_zoom_and_prop_scale_with_non_finite_guards() {
        assert!((camera_distance_to_zoom_unit(3.6).get() - 0.0).abs() < 1e-5);
        assert!((camera_distance_to_zoom_unit(2.1).get() - 0.5).abs() < 1e-5);
        assert!((camera_distance_to_zoom_unit(0.6).get() - 1.0).abs() < 1e-5);
        assert!((camera_distance_to_zoom_unit(f32::NAN).get() - 0.5).abs() < 1e-5);

        assert!((prop_scale_to_unit(0.25).get() - 0.0).abs() < 1e-5);
        assert!((prop_scale_to_unit(1.50).get() - 0.5).abs() < 1e-5);
        assert!((prop_scale_to_unit(2.75).get() - 1.0).abs() < 1e-5);
        assert!((prop_scale_to_unit(f32::INFINITY).get() - 0.3).abs() < 1e-5);
    }
}
