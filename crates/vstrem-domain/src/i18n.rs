//! Plane 1 (`Fond`) Fluent ID lookup table for [`I18nKey`].

use super::i18n_ambiance::AmbianceI18nKey;
use super::i18n_face::FaceI18nKey;
pub use super::i18n_keys::I18nKey;
use super::i18n_pages::PageI18nKey;
use super::i18n_props::PropsFxI18nKey;
use super::i18n_system::SystemI18nKey;

impl I18nKey {
    /// Base key-to-Fluent-ID table for `locales/*.ftl` parity verification.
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
        (Self::StorybookTitle, "storybook-title"),
        (
            Self::StorybookChapterFoundations,
            "storybook-chapter-foundations",
        ),
        (Self::StorybookChapterAtoms, "storybook-chapter-atoms"),
        (
            Self::StorybookChapterMolecules,
            "storybook-chapter-molecules",
        ),
        (
            Self::StorybookChapterOrganisms,
            "storybook-chapter-organisms",
        ),
        (Self::StorybookChapterPages, "storybook-chapter-pages"),
        (
            Self::StorybookPresetCleanIdle,
            "storybook-preset-clean-idle",
        ),
        (
            Self::StorybookPresetStagedDrafts,
            "storybook-preset-staged-drafts",
        ),
        (Self::StorybookPresetOscWave, "storybook-preset-osc-wave"),
        (
            Self::StorybookPresetWarningOverload,
            "storybook-preset-warning-overload",
        ),
        (Self::StorybookInspectorKnobs, "storybook-inspector-knobs"),
        (Self::StorybookXrayToggle, "storybook-xray-toggle"),
        (Self::StorybookForceState, "storybook-force-state"),
        (Self::StorybookEventLog, "storybook-event-log"),
        (
            Self::StorybookPagesPlaceholder,
            "storybook-pages-placeholder",
        ),
        (Self::StorybookLocaleToggle, "storybook-locale-toggle"),
    ];

    /// Returns all key-to-Fluent-ID pairs across base and page-specific keys.
    #[must_use]
    pub fn all_entries() -> Vec<(Self, &'static str)> {
        let mut all = Self::ENTRIES.to_vec();
        all.extend(
            PageI18nKey::ENTRIES
                .iter()
                .map(|(k, id)| (Self::Page(*k), *id)),
        );
        all.extend(
            FaceI18nKey::ENTRIES
                .iter()
                .map(|(k, id)| (Self::Face(*k), *id)),
        );
        all.extend(
            AmbianceI18nKey::ENTRIES
                .iter()
                .map(|(k, id)| (Self::Ambiance(*k), *id)),
        );
        all.extend(
            PropsFxI18nKey::ENTRIES
                .iter()
                .map(|(k, id)| (Self::PropsFx(*k), *id)),
        );
        all.extend(
            SystemI18nKey::ENTRIES
                .iter()
                .map(|(k, id)| (Self::System(*k), *id)),
        );
        all
    }

    /// Returns the canonical Project Fluent message identifier (`kebab-case`).
    #[must_use]
    pub fn ftl_id(self) -> &'static str {
        match self {
            Self::Page(p) => p.ftl_id(),
            Self::Face(f) => f.ftl_id(),
            Self::Ambiance(a) => a.ftl_id(),
            Self::PropsFx(pf) => pf.ftl_id(),
            Self::System(sys) => sys.ftl_id(),
            _ => Self::ENTRIES
                .iter()
                .find_map(|(key, id)| if *key == self { Some(*id) } else { None })
                .unwrap_or("unknown"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::I18nKey;

    #[test]
    fn every_entry_maps_to_non_empty_kebab_id() {
        let all = I18nKey::all_entries();
        assert_ne!(all, []);
        for (key, expected) in all {
            assert_eq!(key.ftl_id(), expected);
            assert_ne!(expected, "");
        }
    }
}
