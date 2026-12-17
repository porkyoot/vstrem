//! Plane 1 (`Fond`) strongly typed Fluent i18n keys (zero human prose in Rust).

use serde::{Deserialize, Serialize};

/// Strongly typed Fluent localization key resolved exclusively from `locales/*.ftl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum I18nKey {
    /// Consolidated MVP View 1: Direct & Camera.
    ViewDirectCamera,
    /// Consolidated MVP View 2: Avatar & Tracking.
    ViewAvatarTracking,
    /// Consolidated MVP View 3: Face & Expressions.
    ViewFaceExpressions,
    /// Consolidated MVP View 4: Ambiance (Wind & CIELAB Lighting).
    ViewAmbiance,
    /// Consolidated MVP View 5: System & Logs.
    ViewSystemLogs,
    /// Action label: load a `.vrm` avatar file.
    ActionLoadVrm,
    /// Action label: toggle VR Comfort (`64dp`) density mode.
    ActionToggleVrComfort,
    /// Status badge: `PipeWire` `DMA-BUF` stream live.
    StatusPipeWireLive,
    /// Status badge: OSC tracking receiver active.
    StatusOscReceiving,
    /// Telemetry event: VRM avatar loaded successfully.
    StatusAvatarLoaded,
    /// Telemetry event: VRM avatar failed to load.
    StatusAvatarLoadFailed,
    /// Navigation rail destination: Live Studio.
    NavLive,
    /// Navigation rail destination: Avatar.
    NavAvatar,
    /// Navigation rail destination: Face.
    NavFace,
    /// Navigation rail destination: Ambiance.
    NavAmbiance,
    /// Navigation rail destination: Props & FX.
    NavPropsFx,
    /// Navigation rail destination: System.
    NavSystem,
    /// Shell rail master toggle: Virtual Camera.
    ShellVirtualCamera,
    /// Shell rail toggle: Collapse or expand Supporting Inspector.
    ShellInspectorCollapse,
    /// Shell rail toggle: Solarized Dark / Light theme.
    ShellThemeToggle,
    /// Staging bar action: discard draft changes.
    StagingDiscardDraft,
    /// Staging bar action: apply draft changes to live stream.
    StagingCommitToLive,
    /// Staging bar badge: pending staged changes count.
    StagingPendingLabel,
    /// Live `PiP` monitor indicator badge.
    PipLiveBadge,
    /// Live `PiP` monitor frame-rate readout.
    PipFpsLabel,
    /// Slider stepper decrement button accessible label.
    SliderDecrement,
    /// Slider stepper increment button accessible label.
    SliderIncrement,
    /// Slider value accessible role description.
    SliderValueRole,
    /// Threshold comparator button: greater or equal (`>=`).
    ComparatorGreaterEqual,
    /// Threshold comparator button: less or equal (`<=`).
    ComparatorLessEqual,
    /// Expression tile: live detection active indicator.
    ExpressionLiveDetected,
    /// Expression tile: active inspector edit target indicator.
    ExpressionEditTarget,
    /// Orbital direction sphere: azimuth angle readout label.
    OrbitalAzimuthLabel,
    /// Orbital direction sphere: elevation angle readout label.
    OrbitalElevationLabel,
    /// Orbital direction sphere accessible role.
    OrbitalSphereRole,
    /// CIELAB color picker: outer `L*` luminance ring.
    ColorPickerLuminanceRing,
    /// CIELAB color picker: inner `a*b*` chromatic disc.
    ColorPickerChromaticDisc,
    /// CIELAB color picker: current live color swatch.
    ColorPickerSwatchLive,
    /// CIELAB color picker: staged draft color swatch.
    ColorPickerSwatchStaged,
    /// Spring & speed curve editor accessible role.
    SpringCurveGraphRole,
    /// Spring curve editor: stiffness parameter label.
    SpringCurveStiffness,
    /// Spring curve editor: damping ratio parameter label.
    SpringCurveDamping,
    /// Floating toolbar accessible landmark label.
    ToolbarFloatingRole,
    /// Tonal inspector card accessible region label.
    InspectorCardRole,
    /// Generic button atom accessible role label.
    AtomButtonRole,
    /// Generic switch atom accessible role label.
    AtomSwitchRole,
    /// Generic media thumbnail atom accessible role label.
    AtomThumbnailRole,
    /// Generic telemetry badge atom accessible role label.
    AtomBadgeRole,
    /// Generic segmented group accessible role label.
    SegmentedGroupRole,
}

impl I18nKey {
    /// Complete key-to-Fluent-ID table for `locales/*.ftl` parity verification.
    pub const ENTRIES: &[(Self, &str)] = &[
        (Self::ViewDirectCamera, "view-direct-camera"),
        (Self::ViewAvatarTracking, "view-avatar-tracking"),
        (Self::ViewFaceExpressions, "view-face-expressions"),
        (Self::ViewAmbiance, "view-ambiance"),
        (Self::ViewSystemLogs, "view-system-logs"),
        (Self::ActionLoadVrm, "action-load-vrm"),
        (Self::ActionToggleVrComfort, "action-toggle-vr-comfort"),
        (Self::StatusPipeWireLive, "status-pipewire-live"),
        (Self::StatusOscReceiving, "status-osc-receiving"),
        (Self::StatusAvatarLoaded, "status-avatar-loaded"),
        (Self::StatusAvatarLoadFailed, "status-avatar-load-failed"),
        (Self::NavLive, "nav-live"),
        (Self::NavAvatar, "nav-avatar"),
        (Self::NavFace, "nav-face"),
        (Self::NavAmbiance, "nav-ambiance"),
        (Self::NavPropsFx, "nav-props-fx"),
        (Self::NavSystem, "nav-system"),
        (Self::ShellVirtualCamera, "shell-virtual-camera"),
        (Self::ShellInspectorCollapse, "shell-inspector-collapse"),
        (Self::ShellThemeToggle, "shell-theme-toggle"),
        (Self::StagingDiscardDraft, "staging-discard-draft"),
        (Self::StagingCommitToLive, "staging-commit-to-live"),
        (Self::StagingPendingLabel, "staging-pending-label"),
        (Self::PipLiveBadge, "pip-live-badge"),
        (Self::PipFpsLabel, "pip-fps-label"),
        (Self::SliderDecrement, "slider-decrement"),
        (Self::SliderIncrement, "slider-increment"),
        (Self::SliderValueRole, "slider-value-role"),
        (Self::ComparatorGreaterEqual, "comparator-greater-equal"),
        (Self::ComparatorLessEqual, "comparator-less-equal"),
        (Self::ExpressionLiveDetected, "expression-live-detected"),
        (Self::ExpressionEditTarget, "expression-edit-target"),
        (Self::OrbitalAzimuthLabel, "orbital-azimuth-label"),
        (Self::OrbitalElevationLabel, "orbital-elevation-label"),
        (Self::OrbitalSphereRole, "orbital-sphere-role"),
        (
            Self::ColorPickerLuminanceRing,
            "color-picker-luminance-ring",
        ),
        (
            Self::ColorPickerChromaticDisc,
            "color-picker-chromatic-disc",
        ),
        (Self::ColorPickerSwatchLive, "color-picker-swatch-live"),
        (Self::ColorPickerSwatchStaged, "color-picker-swatch-staged"),
        (Self::SpringCurveGraphRole, "spring-curve-graph-role"),
        (Self::SpringCurveStiffness, "spring-curve-stiffness"),
        (Self::SpringCurveDamping, "spring-curve-damping"),
        (Self::ToolbarFloatingRole, "toolbar-floating-role"),
        (Self::InspectorCardRole, "inspector-card-role"),
        (Self::AtomButtonRole, "atom-button-role"),
        (Self::AtomSwitchRole, "atom-switch-role"),
        (Self::AtomThumbnailRole, "atom-thumbnail-role"),
        (Self::AtomBadgeRole, "atom-badge-role"),
        (Self::SegmentedGroupRole, "segmented-group-role"),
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
    use super::I18nKey;

    #[test]
    fn every_entry_maps_to_non_empty_kebab_id() {
        assert_ne!(I18nKey::ENTRIES, []);
        for (key, expected) in I18nKey::ENTRIES {
            assert_eq!(key.ftl_id(), *expected);
            assert_ne!(*expected, "");
        }
    }
}
