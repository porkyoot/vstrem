//! Pure live tracking, ghost-threshold, gaze, and bone-offset view-model for `StudioViewProps`.

use vstrem_domain::{
    AppState, ArkitBlendshape, AutoBlinkMode, BoneGizmoMode, EmotionPreset, ExpressionBlendMode,
    FaceCameraSource, GazeMode, GhostThreshold, HumanoidBone, OcularClamps, OscChannelMask,
    OscStatus, ThresholdComparator, TrackingProtocol, UnitFloat, WinkState,
};

/// Live tracking, ghost-threshold, eye-gaze, and bone-offset projection for screens `03, 04, 06..08`.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackingViewProps {
    /// Formatted OSC status & throughput badge string (`:39539 · 60 pkt/s · 4.2 kbps`).
    pub osc_badge_text: String,
    /// Whether the OSC UDP receiver is actively receiving packets.
    pub osc_receiving: bool,
    /// Detected active external tracking protocol (`Vmc` / `VrcftV2` / `None`).
    pub osc_protocol: TrackingProtocol,
    /// Active OSC channel filter mask (`Body`, `Hands`, `Face`).
    pub osc_channels: OscChannelMask,
    /// Kalman / 1-Euro smoothing strength in `[0.0, 1.0]` (`screen-03`).
    pub kalman_smoothing: UnitFloat,
    /// Active face-tracking camera source (`Webcam` vs `Vmc` on `screen-06`).
    pub camera_source: FaceCameraSource,
    /// Global face-tracking sensitivity (`screen-06` `5602`).
    pub global_sensitivity: UnitFloat,
    /// Active target emotion tile/chip (`screen-06` & `screen-08`).
    pub selected_emotion: EmotionPreset,
    /// Raw live `JawOpen` blendshape weight (`screen-06` Cyan ghost bar).
    pub jaw_open_live: UnitFloat,
    /// Raw live `BrowInnerUp` blendshape weight (`screen-06` Cyan ghost bar).
    pub brow_inner_up_live: UnitFloat,
    /// Raw live `BrowDown` blendshape weight (`screen-06` `Angry` tile).
    pub angry_live: UnitFloat,
    /// Raw live `MouthSmile` blendshape weight (`screen-06` `Smirk` tile).
    pub smirk_live: UnitFloat,
    /// Ghost-threshold rule for `JawOpen` / `Surprised` (`screen-06`).
    pub jaw_rule: GhostThreshold,
    /// Ghost-threshold rule for `BrowInnerUp` / `Happy` (`screen-06`).
    pub brow_rule: GhostThreshold,
    /// Ghost-threshold rule for `Angry` (`screen-06`).
    pub angry_rule: GhostThreshold,
    /// Ghost-threshold rule for `Relaxed` / `Smirk` (`screen-06`).
    pub smirk_rule: GhostThreshold,
    /// Active eye-gaze mode (`Camera`, `Cursor`, `MicroSaccades` — `screen-07`).
    pub gaze_mode: GazeMode,
    /// Active automatic blink mode (`screen-07`).
    pub auto_blink: AutoBlinkMode,
    /// Active manual wink override (`screen-07`).
    pub wink: WinkState,
    /// Normalized auto-blink interval (`screen-07` `5709`).
    pub blink_interval: UnitFloat,
    /// Normalized auto-blink speed (`screen-07` `5710`).
    pub blink_speed: UnitFloat,
    /// Distinct ocular clamp rules (`screen-07` `5711`..`5713`).
    pub ocular_clamps: OcularClamps,
    /// Pupil dilation / clamp normalized `[0.0, 1.0]` (`screen-07`).
    pub eye_dilation: UnitFloat,
    /// Raw live `EyeBlinkLeft` weight (`screen-07` ghost bar).
    pub blink_left_live: UnitFloat,
    /// Raw live `EyeBlinkRight` weight (`screen-07` ghost bar).
    pub blink_right_live: UnitFloat,
    /// Normalized vertical gaze `[0.0, 1.0]` (`screen-07` ghost bar).
    pub eye_y_live: UnitFloat,
    /// Expression superposition blend mode (`screen-08` `5806`).
    pub blend_mode: ExpressionBlendMode,
    /// Expression mixer sensitivity (`screen-08` `5810`).
    pub mixer_sensitivity: UnitFloat,
    /// Currently selected humanoid bone in the offset editor (`screen-04`).
    pub selected_bone: HumanoidBone,
    /// Active 3D bone gizmo mode (`Rotate` vs `Translate` — `screen-04` `5402`).
    pub bone_gizmo_mode: BoneGizmoMode,
    /// Whether `L <-> R` mirror symmetry is enabled (`screen-04`).
    pub bone_mirror_symmetry: bool,
    /// Current Euler XYZ rotation offset in radians for `selected_bone` (`screen-04`).
    pub bone_offset_rad: [f32; 3],
}

/// Maps a signed bone Euler angle in `[-PI/2, +PI/2]` radians to a normalized slider `[0.0, 1.0]`.
#[must_use]
pub fn bone_rad_to_slider(rad: f32) -> UnitFloat {
    if !rad.is_finite() {
        return UnitFloat::clamped(0.5);
    }
    UnitFloat::clamped((rad / core::f32::consts::PI) + 0.5)
}

/// Formats an [`OscStatus`] and optional throughput metrics into a compact monospace badge string.
#[must_use]
pub fn format_osc_badge(status: OscStatus, pkt_per_s: u32, kbps: f32, jitter_ms: f32) -> String {
    match status {
        OscStatus::Receiving { port } => {
            format!(":{port} · {pkt_per_s} pkt/s · {kbps:.1} kbps · {jitter_ms:.1} ms")
        }
        OscStatus::Listening { port } => format!(":{port} · 0 pkt/s"),
        OscStatus::Disconnected => ":39539 · 0 pkt/s".to_owned(),
    }
}

fn default_rule(staged: &AppState, preset: EmotionPreset, fallback: f32) -> GhostThreshold {
    staged
        .expression_thresholds
        .get(&preset)
        .copied()
        .unwrap_or_else(|| GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(fallback),
            disable_blink_while_active: false,
        })
}

const fn max_blendshape_pair(
    bs: &vstrem_domain::BlendshapeArray,
    a: ArkitBlendshape,
    b: ArkitBlendshape,
) -> UnitFloat {
    UnitFloat::clamped(bs.get(a).get().max(bs.get(b).get()))
}

fn selected_bone_euler_rad(staged: &AppState) -> [f32; 3] {
    let selected = staged.tracking_tuning.selected_bone;
    staged
        .bone_offsets
        .get(&selected)
        .map_or([0.0; 3], |o| o.euler_offset_rad.to_array())
}

impl TrackingViewProps {
    /// Projects live & staged [`AppState`] tracking fields into [`TrackingViewProps`].
    #[must_use]
    pub fn from_app_state(live: &AppState, staged: &AppState) -> Self {
        let tuning = staged.tracking_tuning;
        let eye_y = f32::midpoint(live.facial.eye_left_y.get(), live.facial.eye_right_y.get());
        let bs = &live.expression.tracked_blendshapes;
        let angry_pair = (
            ArkitBlendshape::BrowDownLeft,
            ArkitBlendshape::BrowDownRight,
        );
        let smirk_pair = (
            ArkitBlendshape::MouthSmileLeft,
            ArkitBlendshape::MouthSmileRight,
        );
        Self {
            osc_badge_text: format_osc_badge(live.motion.osc_status, 0, 0.0, 0.0),
            osc_receiving: matches!(live.motion.osc_status, OscStatus::Receiving { .. }),
            osc_protocol: live.facial.protocol,
            osc_channels: tuning.osc_channels,
            kalman_smoothing: tuning.kalman_smoothing,
            camera_source: tuning.camera_source,
            global_sensitivity: tuning.global_sensitivity,
            selected_emotion: tuning.selected_emotion,
            jaw_open_live: bs.get(ArkitBlendshape::JawOpen),
            brow_inner_up_live: bs.get(ArkitBlendshape::BrowInnerUp),
            angry_live: max_blendshape_pair(bs, angry_pair.0, angry_pair.1),
            smirk_live: max_blendshape_pair(bs, smirk_pair.0, smirk_pair.1),
            jaw_rule: default_rule(staged, EmotionPreset::Surprised, 0.55),
            brow_rule: default_rule(staged, EmotionPreset::Happy, 0.50),
            angry_rule: default_rule(staged, EmotionPreset::Angry, 0.60),
            smirk_rule: default_rule(staged, EmotionPreset::Relaxed, 0.45),
            gaze_mode: tuning.gaze_mode,
            auto_blink: staged.expression.auto_blink,
            wink: staged.expression.wink,
            blink_interval: staged.expression.blink_interval,
            blink_speed: staged.expression.blink_speed,
            ocular_clamps: tuning.ocular_clamps,
            eye_dilation: staged.facial.eye_dilation,
            blink_left_live: bs.get(ArkitBlendshape::EyeBlinkLeft),
            blink_right_live: bs.get(ArkitBlendshape::EyeBlinkRight),
            eye_y_live: UnitFloat::clamped(eye_y.mul_add(0.5, 0.5)),
            blend_mode: tuning.blend_mode,
            mixer_sensitivity: tuning.mixer_sensitivity,
            selected_bone: tuning.selected_bone,
            bone_gizmo_mode: tuning.bone_gizmo_mode,
            bone_mirror_symmetry: tuning.bone_mirror_symmetry,
            bone_offset_rad: selected_bone_euler_rad(staged),
        }
    }
}

#[cfg(test)]
mod tests {
    use core::f32::consts::FRAC_PI_2;

    use vstrem_domain::{
        AppState, ArkitBlendshape, HumanoidBone, OscStatus, SymmetricBoneOffset, UnitFloat,
    };

    use super::{TrackingViewProps, bone_rad_to_slider, format_osc_badge};

    #[test]
    fn projects_live_blendshapes_bone_offsets_and_osc_badges() {
        assert!((bone_rad_to_slider(0.0).get() - 0.5).abs() < 1e-5);
        assert!((bone_rad_to_slider(FRAC_PI_2).get() - 1.0).abs() < 1e-5);
        assert!((bone_rad_to_slider(-FRAC_PI_2).get() - 0.0).abs() < 1e-5);
        assert!((bone_rad_to_slider(f32::NAN).get() - 0.5).abs() < 1e-5);
        assert!(
            format_osc_badge(OscStatus::Receiving { port: 9000 }, 60, 4.5, 1.2)
                .contains("60 pkt/s")
        );
        assert!(
            format_osc_badge(OscStatus::Listening { port: 9000 }, 0, 0.0, 0.0).contains(":9000")
        );
        assert!(format_osc_badge(OscStatus::Disconnected, 0, 0.0, 0.0).contains(":39539"));

        let mut live = AppState::default();
        live.expression
            .tracked_blendshapes
            .set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.72));
        live.motion.osc_status = OscStatus::Receiving { port: 39_539 };
        let mut staged = live.clone();
        staged.bone_offsets.insert(
            HumanoidBone::LeftUpperArm,
            SymmetricBoneOffset {
                bone: HumanoidBone::LeftUpperArm,
                euler_offset_rad: vstrem_domain::SphericalDirection::new(0.0, 0.4).to_unit_vec3(),
                mirror_symmetry: true,
            },
        );
        let props = TrackingViewProps::from_app_state(&live, &staged);
        assert!((props.jaw_open_live.get() - 0.72).abs() < 1e-5);
        assert!(props.osc_receiving);
        assert!(props.bone_offset_rad[1] > 0.3);
        assert!((props.jaw_rule.threshold.get() - 0.55).abs() < 1e-5);
    }
}
