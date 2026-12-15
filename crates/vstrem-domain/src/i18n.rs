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
}
