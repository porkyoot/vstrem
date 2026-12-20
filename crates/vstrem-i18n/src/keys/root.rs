//! Root [`I18nKey`] enum, `O(1)` `const fn ftl_id()`, and zero-allocation `ALL` slice.

use super::ambiance::AmbianceI18nKey;
use super::face::FaceI18nKey;
use super::pages::PageI18nKey;
use super::props::PropsFxI18nKey;
use super::system::SystemI18nKey;

define_root_i18n_enum! {
    flat: [
        /// Consolidated MVP View 1: Direct & Camera.
        ViewDirectCamera => "view-direct-camera",
        /// Consolidated MVP View 2: Avatar & Tracking.
        ViewAvatarTracking => "view-avatar-tracking",
        /// Consolidated MVP View 3: Face & Expressions.
        ViewFaceExpressions => "view-face-expressions",
        /// Consolidated MVP View 4: Ambiance (Wind & CIELAB Lighting).
        ViewAmbiance => "view-ambiance",
        /// Consolidated MVP View 5: System & Logs.
        ViewSystemLogs => "view-system-logs",
        /// Action label: load a `.vrm` avatar file.
        ActionLoadVrm => "action-load-vrm",
        /// Action label: toggle VR Comfort (`64dp`) density mode.
        ActionToggleVrComfort => "action-toggle-vr-comfort",
        /// Status badge: `PipeWire` `DMA-BUF` stream live.
        StatusPipeWireLive => "status-pipewire-live",
        /// Status badge: OSC tracking receiver active.
        StatusOscReceiving => "status-osc-receiving",
        /// Telemetry event: VRM avatar loaded successfully.
        StatusAvatarLoaded => "status-avatar-loaded",
        /// Telemetry event: VRM avatar failed to load.
        StatusAvatarLoadFailed => "status-avatar-load-failed",
        /// Navigation rail destination: Live Studio.
        NavLive => "nav-live",
        /// Navigation rail destination: Avatar.
        NavAvatar => "nav-avatar",
        /// Navigation rail destination: Face.
        NavFace => "nav-face",
        /// Navigation rail destination: Ambiance.
        NavAmbiance => "nav-ambiance",
        /// Navigation rail destination: Props & FX.
        NavPropsFx => "nav-props-fx",
        /// Navigation rail destination: System.
        NavSystem => "nav-system",
        /// Shell rail master toggle: Virtual Camera.
        ShellVirtualCamera => "shell-virtual-camera",
        /// Shell rail toggle: Collapse or expand Supporting Inspector.
        ShellInspectorCollapse => "shell-inspector-collapse",
        /// Shell rail toggle: Solarized Dark / Light theme.
        ShellThemeToggle => "shell-theme-toggle",
        /// Staging bar action: discard draft changes.
        StagingDiscardDraft => "staging-discard-draft",
        /// Staging bar action: apply draft changes to live stream.
        StagingCommitToLive => "staging-commit-to-live",
        /// Staging bar badge: pending staged changes count.
        StagingPendingLabel => "staging-pending-label",
        /// Live `PiP` monitor indicator badge.
        PipLiveBadge => "pip-live-badge",
        /// Live `PiP` monitor interpolated badge (`LIVE · { $fps } FPS`).
        PipLiveFpsBadge => "pip-live-fps-badge",
        /// Live `PiP` monitor frame-rate readout.
        PipFpsLabel => "pip-fps-label",
        /// Slider stepper decrement button accessible label.
        SliderDecrement => "slider-decrement",
        /// Slider stepper increment button accessible label.
        SliderIncrement => "slider-increment",
        /// Slider value accessible role description.
        SliderValueRole => "slider-value-role",
        /// Threshold comparator button: greater or equal (`>=`).
        ComparatorGreaterEqual => "comparator-greater-equal",
        /// Threshold comparator button: less or equal (`<=`).
        ComparatorLessEqual => "comparator-less-equal",
        /// Expression tile: live detection active indicator.
        ExpressionLiveDetected => "expression-live-detected",
        /// Expression tile: active inspector edit target indicator.
        ExpressionEditTarget => "expression-edit-target",
        /// Orbital direction sphere: azimuth angle readout label.
        OrbitalAzimuthLabel => "orbital-azimuth-label",
        /// Orbital direction sphere: elevation angle readout label.
        OrbitalElevationLabel => "orbital-elevation-label",
        /// Orbital direction sphere accessible role.
        OrbitalSphereRole => "orbital-sphere-role",
        /// CIELAB color picker: outer `L*` luminance ring.
        ColorPickerLuminanceRing => "color-picker-luminance-ring",
        /// CIELAB color picker: inner `a*b*` chromatic disc.
        ColorPickerChromaticDisc => "color-picker-chromatic-disc",
        /// CIELAB color picker: current live color swatch.
        ColorPickerSwatchLive => "color-picker-swatch-live",
        /// CIELAB color picker: staged draft color swatch.
        ColorPickerSwatchStaged => "color-picker-swatch-staged",
        /// Spring & speed curve editor accessible role.
        SpringCurveGraphRole => "spring-curve-graph-role",
        /// Spring curve editor: stiffness parameter label.
        SpringCurveStiffness => "spring-curve-stiffness",
        /// Spring curve editor: damping ratio parameter label.
        SpringCurveDamping => "spring-curve-damping",
        /// Floating toolbar accessible landmark label.
        ToolbarFloatingRole => "toolbar-floating-role",
        /// Tonal inspector card accessible region label.
        InspectorCardRole => "inspector-card-role",
        /// Generic button atom accessible role label.
        AtomButtonRole => "atom-button-role",
        /// Generic switch atom accessible role label.
        AtomSwitchRole => "atom-switch-role",
        /// Generic media thumbnail atom accessible role label.
        AtomThumbnailRole => "atom-thumbnail-role",
        /// Generic telemetry badge atom accessible role label.
        AtomBadgeRole => "atom-badge-role",
        /// Generic segmented group accessible role label.
        SegmentedGroupRole => "segmented-group-role",
        /// Storybook window title.
        StorybookTitle => "storybook-title",
        /// Storybook chapter 00: Foundations & Tokens.
        StorybookChapterFoundations => "storybook-chapter-foundations",
        /// Storybook chapter 01: Atoms.
        StorybookChapterAtoms => "storybook-chapter-atoms",
        /// Storybook chapter 02: Molecules.
        StorybookChapterMolecules => "storybook-chapter-molecules",
        /// Storybook chapter 03: Organisms.
        StorybookChapterOrganisms => "storybook-chapter-organisms",
        /// Storybook chapter 04: Pages Sandbox.
        StorybookChapterPages => "storybook-chapter-pages",
        /// Storybook fixture preset: Clean Idle.
        StorybookPresetCleanIdle => "storybook-preset-clean-idle",
        /// Storybook fixture preset: Live with Staged Drafts.
        StorybookPresetStagedDrafts => "storybook-preset-staged-drafts",
        /// Storybook fixture preset: OSC Calibration Wave.
        StorybookPresetOscWave => "storybook-preset-osc-wave",
        /// Storybook fixture preset: Warning Overload.
        StorybookPresetWarningOverload => "storybook-preset-warning-overload",
        /// Storybook right inspector heading: Knobs & X-Ray.
        StorybookInspectorKnobs => "storybook-inspector-knobs",
        /// Storybook X-Ray layout overlay toggle.
        StorybookXrayToggle => "storybook-xray-toggle",
        /// Storybook manual interaction state override label.
        StorybookForceState => "storybook-force-state",
        /// Storybook state override: Auto.
        StorybookStateAuto => "storybook-state-auto",
        /// Storybook state override: Resting.
        StorybookStateResting => "storybook-state-resting",
        /// Storybook state override: Hovered.
        StorybookStateHovered => "storybook-state-hovered",
        /// Storybook state override: VR Focus.
        StorybookStateVrFocused => "storybook-state-vr-focused",
        /// Storybook state override: Pressed.
        StorybookStatePressed => "storybook-state-pressed",
        /// Storybook state override: Disabled.
        StorybookStateDisabled => "storybook-state-disabled",
        /// Storybook live UI event log heading.
        StorybookEventLog => "storybook-event-log",
        /// Storybook chapter 04 placeholder story label.
        StorybookPagesPlaceholder => "storybook-pages-placeholder",
        /// Storybook language toggle (`fr-FR` / `en-US`).
        StorybookLocaleToggle => "storybook-locale-toggle",
        /// Storybook button to simulate +1 pending staged edit.
        StorybookSimulateEdit => "storybook-simulate-edit",
        /// Storybook interactive playground mode label.
        StorybookModeInteractive => "storybook-mode-interactive",
        /// Storybook forced state inspection mode label.
        StorybookModeForced => "storybook-mode-forced",
        /// Storybook live calibration wave toggle label.
        StorybookLiveWaveToggle => "storybook-live-wave-toggle",
    ],
    groups: [
        /// Page-specific keys for Studio Batch A (`screen-01`..`05`).
        Page(PageI18nKey),
        /// Page-specific keys for Destination 3 (`Face`, `screen-06`..`08`).
        Face(FaceI18nKey),
        /// Page-specific keys for Destination 4 (`Ambiance`, `screen-09`..`11`).
        Ambiance(AmbianceI18nKey),
        /// Page-specific keys for Destination 5 (`Props & FX`, `screen-12`..`13`).
        PropsFx(PropsFxI18nKey),
        /// Page-specific keys for Destination 6 (`System`, `screen-14`).
        System(SystemI18nKey),
    ]
}

#[cfg(test)]
mod tests {
    use super::I18nKey;

    #[test]
    fn every_key_maps_to_non_empty_kebab_id() {
        assert_ne!(I18nKey::ALL, []);
        for &key in I18nKey::ALL {
            assert_ne!(key.ftl_id(), "");
        }
    }
}
