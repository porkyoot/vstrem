//! Plane 1 (`Fond`) page-specific Fluent i18n keys for Studio Batch A (`screen-01`..`05`).

use serde::{Deserialize, Serialize};

/// Strongly typed Fluent keys for `ShellLayout` stage overlays and Batch A screens (`01`..`05`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PageI18nKey {
    /// Stage viewport slot accessible role.
    StageViewportRole,
    /// Stage 3D overlay badge: Direct On-Air.
    StageOverlayDirect,
    /// Stage 3D overlay badge: Turntable Pedestal.
    StageOverlayPedestal,
    /// Stage 3D overlay badge: X-Ray Armature Skeleton.
    StageOverlayXraySkeleton,
    /// Stage 3D overlay badge: 3D Spherical Bone Gizmo.
    StageOverlayBoneGizmo,
    /// Stage 3D overlay badge: `SpringBone` Capsules & Colliders.
    StageOverlaySpringCapsules,
    /// Screen 01: Live Studio title.
    ScreenLiveStudio,
    /// Screen 01: Camera Presets section.
    LiveCameraPresetsTitle,
    /// Screen 01: Bust camera preset.
    LivePresetBust,
    /// Screen 01: Close-Up camera preset.
    LivePresetCloseUp,
    /// Screen 01: Full Body camera preset.
    LivePresetFullBody,
    /// Screen 01: Desk camera preset.
    LivePresetDesk,
    /// Screen 01: Active Props section.
    LiveActivePropsTitle,
    /// Screen 01: Headphones prop switch.
    LivePropHeadphones,
    /// Screen 01: Desk Mic prop switch.
    LivePropMic,
    /// Screen 01: Glasses prop switch.
    LivePropGlasses,
    /// Screen 01: Instant FX section.
    LiveInstantFxTitle,
    /// Screen 01: Confetti FX trigger.
    LiveFxConfetti,
    /// Screen 01: Sparkles FX trigger.
    LiveFxSparkles,
    /// Screen 01: Spotlight FX trigger.
    LiveFxSpotlight,
    /// Screen 01: Hearts FX trigger.
    LiveFxHearts,
    /// Screen 01: Auto Screen color sync switch.
    LiveAutoScreenSync,
    /// Screen 01: Persp/Ortho camera projection toggle.
    LiveCameraProjection,
    /// Screen 01: Camera zoom vertical slider.
    LiveCameraZoom,
    /// Screen 01: Aspect ratio 5-stop slider.
    LiveAspectRatio,
    /// Aspect ratio `21:9`.
    Ratio21x9,
    /// Aspect ratio `16:9`.
    Ratio16x9,
    /// Aspect ratio `4:3`.
    Ratio4x3,
    /// Aspect ratio `1:1`.
    Ratio1x1,
    /// Aspect ratio `9:16`.
    Ratio9x16,
    /// Avatar sub-tab: Library (`screen-02`).
    AvatarTabLibrary,
    /// Avatar sub-tab: OSC & Kalman (`screen-03`).
    AvatarTabOscKalman,
    /// Avatar sub-tab: Bone Offsets (`screen-04`).
    AvatarTabBoneOffsets,
    /// Avatar sub-tab: `SpringBones` (`screen-05`).
    AvatarTabSpringBones,
    /// Screen 02: Import `.VRM` Model CTA.
    AvatarImportVrm,
    /// Screen 02: Filter VRM 1.0 chip.
    AvatarFilterVrm10,
    /// Screen 02: Filter VRM 0.x chip.
    AvatarFilterVrm0x,
    /// Screen 02: Turntable speed `0.5x`.
    AvatarTurntableSpeed05x,
    /// Screen 02: Turntable speed `1.0x`.
    AvatarTurntableSpeed10x,
    /// Screen 02: Turntable Play/Pause.
    AvatarTurntablePlayPause,
    /// Screen 03: OSC stream status.
    OscStatusTitle,
    /// Screen 03: Babble tracking source.
    OscSourceBabble,
    /// Screen 03: `SteamVR` / Monado tracking source.
    OscSourceMonado,
    /// Screen 03: `MediaPipe` tracking source.
    OscSourceMediaPipe,
    /// Screen 03: Body channel switch.
    OscChannelBody,
    /// Screen 03: Hands channel switch.
    OscChannelHands,
    /// Screen 03: Face channel switch.
    OscChannelFace,
    /// Screen 03: Kalman smoothing slider.
    KalmanSmoothingTitle,
    /// Screen 03: X-Ray layer filter chip.
    XrayLayerFilter,
    /// Screen 03: Blendshapes micro-bars.
    BlendshapeMonitorTitle,
    /// Screen 04: Mirror symmetry `L <-> R` switch.
    BoneMirrorSymmetry,
    /// Screen 04: Rotation gizmo mode.
    BoneGizmoModeRotate,
    /// Screen 04: Translation gizmo mode.
    BoneGizmoModeTranslate,
    /// Screen 04: Humanoid bone selector.
    BoneSelectorTitle,
    /// Screen 04: Euler X offset slider.
    BoneOffsetX,
    /// Screen 04: Euler Y offset slider.
    BoneOffsetY,
    /// Screen 04: Euler Z offset slider.
    BoneOffsetZ,
    /// Screen 04: Reset selected bone button.
    BoneResetSelected,
    /// Screen 04: Reset all offsets button.
    BoneResetAll,
    /// Screen 05: Add `SpringBone` group button.
    SpringAddGroup,
    /// Screen 05: Hair `SpringBone` group.
    SpringGroupHair,
    /// Screen 05: Ears `SpringBone` group.
    SpringGroupEars,
    /// Screen 05: Cape `SpringBone` group.
    SpringGroupCape,
    /// Screen 05: Stiffness slider.
    SpringStiffness,
    /// Screen 05: Damping slider.
    SpringDamping,
    /// Screen 05: Gravity slider.
    SpringGravity,
    /// Screen 05: Affected by Studio Wind switch.
    SpringAffectedByWind,
    /// Screen 05: Trigger Test Gust / Shake pill.
    SpringTriggerTestGust,
}

impl PageI18nKey {
    /// Complete key-to-Fluent-ID table for Batch A (`screen-01`..`05`).
    pub const ENTRIES: &[(Self, &str)] = &[
        (Self::StageViewportRole, "stage-viewport-role"),
        (Self::StageOverlayDirect, "stage-overlay-direct"),
        (Self::StageOverlayPedestal, "stage-overlay-pedestal"),
        (
            Self::StageOverlayXraySkeleton,
            "stage-overlay-xray-skeleton",
        ),
        (Self::StageOverlayBoneGizmo, "stage-overlay-bone-gizmo"),
        (
            Self::StageOverlaySpringCapsules,
            "stage-overlay-spring-capsules",
        ),
        (Self::ScreenLiveStudio, "screen-live-studio"),
        (Self::LiveCameraPresetsTitle, "live-camera-presets-title"),
        (Self::LivePresetBust, "live-preset-bust"),
        (Self::LivePresetCloseUp, "live-preset-close-up"),
        (Self::LivePresetFullBody, "live-preset-full-body"),
        (Self::LivePresetDesk, "live-preset-desk"),
        (Self::LiveActivePropsTitle, "live-active-props-title"),
        (Self::LivePropHeadphones, "live-prop-headphones"),
        (Self::LivePropMic, "live-prop-mic"),
        (Self::LivePropGlasses, "live-prop-glasses"),
        (Self::LiveInstantFxTitle, "live-instant-fx-title"),
        (Self::LiveFxConfetti, "live-fx-confetti"),
        (Self::LiveFxSparkles, "live-fx-sparkles"),
        (Self::LiveFxSpotlight, "live-fx-spotlight"),
        (Self::LiveFxHearts, "live-fx-hearts"),
        (Self::LiveAutoScreenSync, "live-auto-screen-sync"),
        (Self::LiveCameraProjection, "live-camera-projection"),
        (Self::LiveCameraZoom, "live-camera-zoom"),
        (Self::LiveAspectRatio, "live-aspect-ratio"),
        (Self::Ratio21x9, "ratio-21x9"),
        (Self::Ratio16x9, "ratio-16x9"),
        (Self::Ratio4x3, "ratio-4x3"),
        (Self::Ratio1x1, "ratio-1x1"),
        (Self::Ratio9x16, "ratio-9x16"),
        (Self::AvatarTabLibrary, "avatar-tab-library"),
        (Self::AvatarTabOscKalman, "avatar-tab-osc-kalman"),
        (Self::AvatarTabBoneOffsets, "avatar-tab-bone-offsets"),
        (Self::AvatarTabSpringBones, "avatar-tab-spring-bones"),
        (Self::AvatarImportVrm, "avatar-import-vrm"),
        (Self::AvatarFilterVrm10, "avatar-filter-vrm10"),
        (Self::AvatarFilterVrm0x, "avatar-filter-vrm0x"),
        (Self::AvatarTurntableSpeed05x, "avatar-turntable-speed-05x"),
        (Self::AvatarTurntableSpeed10x, "avatar-turntable-speed-10x"),
        (
            Self::AvatarTurntablePlayPause,
            "avatar-turntable-play-pause",
        ),
        (Self::OscStatusTitle, "osc-status-title"),
        (Self::OscSourceBabble, "osc-source-babble"),
        (Self::OscSourceMonado, "osc-source-monado"),
        (Self::OscSourceMediaPipe, "osc-source-mediapipe"),
        (Self::OscChannelBody, "osc-channel-body"),
        (Self::OscChannelHands, "osc-channel-hands"),
        (Self::OscChannelFace, "osc-channel-face"),
        (Self::KalmanSmoothingTitle, "kalman-smoothing-title"),
        (Self::XrayLayerFilter, "xray-layer-filter"),
        (Self::BlendshapeMonitorTitle, "blendshape-monitor-title"),
        (Self::BoneMirrorSymmetry, "bone-mirror-symmetry"),
        (Self::BoneGizmoModeRotate, "bone-gizmo-mode-rotate"),
        (Self::BoneGizmoModeTranslate, "bone-gizmo-mode-translate"),
        (Self::BoneSelectorTitle, "bone-selector-title"),
        (Self::BoneOffsetX, "bone-offset-x"),
        (Self::BoneOffsetY, "bone-offset-y"),
        (Self::BoneOffsetZ, "bone-offset-z"),
        (Self::BoneResetSelected, "bone-reset-selected"),
        (Self::BoneResetAll, "bone-reset-all"),
        (Self::SpringAddGroup, "spring-add-group"),
        (Self::SpringGroupHair, "spring-group-hair"),
        (Self::SpringGroupEars, "spring-group-ears"),
        (Self::SpringGroupCape, "spring-group-cape"),
        (Self::SpringStiffness, "spring-stiffness"),
        (Self::SpringDamping, "spring-damping"),
        (Self::SpringGravity, "spring-gravity"),
        (Self::SpringAffectedByWind, "spring-affected-by-wind"),
        (Self::SpringTriggerTestGust, "spring-trigger-test-gust"),
    ];

    /// Returns the canonical Project Fluent message identifier (`kebab-case`).
    #[must_use]
    pub fn ftl_id(self) -> &'static str {
        Self::ENTRIES
            .iter()
            .find_map(|(key, id)| if *key == self { Some(*id) } else { None })
            .unwrap_or("unknown")
    }
}

#[cfg(test)]
mod tests {
    use super::PageI18nKey;

    #[test]
    fn page_keys_map_to_non_empty_kebab_ids() {
        for (key, expected) in PageI18nKey::ENTRIES {
            assert_eq!(key.ftl_id(), *expected);
            assert_ne!(*expected, "");
        }
    }
}
