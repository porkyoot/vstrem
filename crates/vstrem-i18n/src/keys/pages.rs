//! Plane 1 (`Fond`) page-specific Fluent i18n keys for Studio Batch A (`screen-01`..`05`).

define_i18n_enum! {
    /// Strongly typed Fluent keys for `ShellLayout` stage overlays and Batch A screens (`01`..`05`).
    pub enum PageI18nKey {
        /// Stage viewport slot accessible role.
        StageViewportRole => "stage-viewport-role",
        /// Stage 3D overlay badge: Direct On-Air.
        StageOverlayDirect => "stage-overlay-direct",
        /// Stage 3D overlay badge: Turntable Pedestal.
        StageOverlayPedestal => "stage-overlay-pedestal",
        /// Stage 3D overlay badge: X-Ray Armature Skeleton.
        StageOverlayXraySkeleton => "stage-overlay-xray-skeleton",
        /// Stage 3D overlay badge: 3D Spherical Bone Gizmo.
        StageOverlayBoneGizmo => "stage-overlay-bone-gizmo",
        /// Stage 3D overlay badge: `SpringBone` Capsules & Colliders.
        StageOverlaySpringCapsules => "stage-overlay-spring-capsules",
        /// Screen 01: Live Studio title.
        ScreenLiveStudio => "screen-live-studio",
        /// Screen 01: Camera Presets section.
        LiveCameraPresetsTitle => "live-camera-presets-title",
        /// Screen 01: Bust camera preset.
        LivePresetBust => "live-preset-bust",
        /// Screen 01: Close-Up camera preset.
        LivePresetCloseUp => "live-preset-close-up",
        /// Screen 01: Full Body camera preset.
        LivePresetFullBody => "live-preset-full-body",
        /// Screen 01: Desk camera preset.
        LivePresetDesk => "live-preset-desk",
        /// Screen 01: Active Props section.
        LiveActivePropsTitle => "live-active-props-title",
        /// Screen 01: Headphones prop switch.
        LivePropHeadphones => "live-prop-headphones",
        /// Screen 01: Desk Mic prop switch.
        LivePropMic => "live-prop-mic",
        /// Screen 01: Glasses prop switch.
        LivePropGlasses => "live-prop-glasses",
        /// Screen 01: Instant FX section.
        LiveInstantFxTitle => "live-instant-fx-title",
        /// Screen 01: Confetti FX trigger.
        LiveFxConfetti => "live-fx-confetti",
        /// Screen 01: Sparkles FX trigger.
        LiveFxSparkles => "live-fx-sparkles",
        /// Screen 01: Spotlight FX trigger.
        LiveFxSpotlight => "live-fx-spotlight",
        /// Screen 01: Hearts FX trigger.
        LiveFxHearts => "live-fx-hearts",
        /// Screen 01: Auto Screen color sync switch.
        LiveAutoScreenSync => "live-auto-screen-sync",
        /// Screen 01: Persp/Ortho camera projection toggle.
        LiveCameraProjection => "live-camera-projection",
        /// Screen 01: Camera zoom vertical slider.
        LiveCameraZoom => "live-camera-zoom",
        /// Screen 01: Aspect ratio 5-stop slider.
        LiveAspectRatio => "live-aspect-ratio",
        /// Aspect ratio `21:9`.
        Ratio21x9 => "ratio-21x9",
        /// Aspect ratio `16:9`.
        Ratio16x9 => "ratio-16x9",
        /// Aspect ratio `4:3`.
        Ratio4x3 => "ratio-4x3",
        /// Aspect ratio `1:1`.
        Ratio1x1 => "ratio-1x1",
        /// Aspect ratio `9:16`.
        Ratio9x16 => "ratio-9x16",
        /// Avatar sub-tab: Library (`screen-02`).
        AvatarTabLibrary => "avatar-tab-library",
        /// Avatar sub-tab: OSC & Kalman (`screen-03`).
        AvatarTabOscKalman => "avatar-tab-osc-kalman",
        /// Avatar sub-tab: Bone Offsets (`screen-04`).
        AvatarTabBoneOffsets => "avatar-tab-bone-offsets",
        /// Avatar sub-tab: `SpringBones` (`screen-05`).
        AvatarTabSpringBones => "avatar-tab-spring-bones",
        /// Screen 02: Import `.VRM` Model CTA.
        AvatarImportVrm => "avatar-import-vrm",
        /// Screen 02: Filter VRM 1.0 chip.
        AvatarFilterVrm10 => "avatar-filter-vrm10",
        /// Screen 02: Filter VRM 0.x chip.
        AvatarFilterVrm0x => "avatar-filter-vrm0x",
        /// Screen 02: Turntable speed `0.5x`.
        AvatarTurntableSpeed05x => "avatar-turntable-speed-05x",
        /// Screen 02: Turntable speed `1.0x`.
        AvatarTurntableSpeed10x => "avatar-turntable-speed-10x",
        /// Screen 02: Turntable Play/Pause.
        AvatarTurntablePlayPause => "avatar-turntable-play-pause",
        /// Screen 03: OSC stream status.
        OscStatusTitle => "osc-status-title",
        /// Screen 03: Babble tracking source.
        OscSourceBabble => "osc-source-babble",
        /// Screen 03: `SteamVR` / Monado tracking source.
        OscSourceMonado => "osc-source-monado",
        /// Screen 03: `MediaPipe` tracking source.
        OscSourceMediaPipe => "osc-source-mediapipe",
        /// Screen 03: Body channel switch.
        OscChannelBody => "osc-channel-body",
        /// Screen 03: Hands channel switch.
        OscChannelHands => "osc-channel-hands",
        /// Screen 03: Face channel switch.
        OscChannelFace => "osc-channel-face",
        /// Screen 03: Kalman smoothing slider.
        KalmanSmoothingTitle => "kalman-smoothing-title",
        /// Screen 03: X-Ray layer filter chip.
        XrayLayerFilter => "xray-layer-filter",
        /// Screen 03: Blendshapes micro-bars.
        BlendshapeMonitorTitle => "blendshape-monitor-title",
        /// Screen 04: Mirror symmetry `L <-> R` switch.
        BoneMirrorSymmetry => "bone-mirror-symmetry",
        /// Screen 04: Rotation gizmo mode.
        BoneGizmoModeRotate => "bone-gizmo-mode-rotate",
        /// Screen 04: Translation gizmo mode.
        BoneGizmoModeTranslate => "bone-gizmo-mode-translate",
        /// Screen 04: Humanoid bone selector.
        BoneSelectorTitle => "bone-selector-title",
        /// Screen 04: Bone angle offset readout (`Base { $base }° + { $delta }°`).
        BoneOffsetReadout => "bone-offset-readout",
        /// Screen 04: Euler X offset slider.
        BoneOffsetX => "bone-offset-x",
        /// Screen 04: Euler Y offset slider.
        BoneOffsetY => "bone-offset-y",
        /// Screen 04: Euler Z offset slider.
        BoneOffsetZ => "bone-offset-z",
        /// Screen 04: Reset selected bone button.
        BoneResetSelected => "bone-reset-selected",
        /// Screen 04: Reset all offsets button.
        BoneResetAll => "bone-reset-all",
        /// Screen 05: Add `SpringBone` group button.
        SpringAddGroup => "spring-add-group",
        /// Screen 05: Hair `SpringBone` group.
        SpringGroupHair => "spring-group-hair",
        /// Screen 05: Ears `SpringBone` group.
        SpringGroupEars => "spring-group-ears",
        /// Screen 05: Cape `SpringBone` group.
        SpringGroupCape => "spring-group-cape",
        /// Screen 05: Stiffness slider.
        SpringStiffness => "spring-stiffness",
        /// Screen 05: Damping slider.
        SpringDamping => "spring-damping",
        /// Screen 05: Gravity slider.
        SpringGravity => "spring-gravity",
        /// Screen 05: Affected by Studio Wind switch.
        SpringAffectedByWind => "spring-affected-by-wind",
        /// Screen 05: Trigger Test Gust / Shake pill.
        SpringTriggerTestGust => "spring-trigger-test-gust",
    }
}

#[cfg(test)]
mod tests {
    use super::PageI18nKey;

    #[test]
    fn page_keys_map_to_non_empty_kebab_ids() {
        assert_ne!(PageI18nKey::ALL, []);
        for &key in PageI18nKey::ALL {
            assert_ne!(key.ftl_id(), "");
        }
    }
}
