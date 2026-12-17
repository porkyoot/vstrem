//! Plane 1 (`Fond`) strongly typed Fluent i18n key enum (leaf module, zero prose).

use serde::{Deserialize, Serialize};

use super::i18n_ambiance::AmbianceI18nKey;
use super::i18n_face::FaceI18nKey;
use super::i18n_pages::PageI18nKey;
use super::i18n_props::PropsFxI18nKey;
use super::i18n_system::SystemI18nKey;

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
    /// Storybook window title.
    StorybookTitle,
    /// Storybook chapter 00: Foundations & Tokens.
    StorybookChapterFoundations,
    /// Storybook chapter 01: Atoms.
    StorybookChapterAtoms,
    /// Storybook chapter 02: Molecules.
    StorybookChapterMolecules,
    /// Storybook chapter 03: Organisms.
    StorybookChapterOrganisms,
    /// Storybook chapter 04: Pages Sandbox.
    StorybookChapterPages,
    /// Storybook fixture preset: Clean Idle.
    StorybookPresetCleanIdle,
    /// Storybook fixture preset: Live with Staged Drafts.
    StorybookPresetStagedDrafts,
    /// Storybook fixture preset: OSC Calibration Wave.
    StorybookPresetOscWave,
    /// Storybook fixture preset: Warning Overload.
    StorybookPresetWarningOverload,
    /// Storybook right inspector heading: Knobs & X-Ray.
    StorybookInspectorKnobs,
    /// Storybook X-Ray layout overlay toggle.
    StorybookXrayToggle,
    /// Storybook manual interaction state override label.
    StorybookForceState,
    /// Storybook live UI event log heading.
    StorybookEventLog,
    /// Storybook chapter 04 placeholder story label.
    StorybookPagesPlaceholder,
    /// Storybook language toggle (`fr-FR` / `en-US`).
    StorybookLocaleToggle,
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
}
