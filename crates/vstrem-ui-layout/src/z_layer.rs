//! Z-layer ordering and declarative `MainWorkspace` overlay anchors (`Z0` full-bleed vs `Z1` HUD).

use serde::{Deserialize, Serialize};

/// Deterministic paint and collision z-layer separating `Z0` stage backdrop from `Z1` UI chrome.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
pub enum ZLayer {
    /// Full-bleed `Z0` stage viewport (`StageViewportSlot`) or full-screen Kitty TUI terminal.
    StageBackground,
    /// Interactive `Z1` UI chrome (`NavRail`, `SupportingInspector`, floating HUD pods, `StagingCommitBar`, `LivePiP`).
    #[default]
    Chrome,
}

/// Declarative absolute positioning anchor inside `MainWorkspace` (`Position::Relative`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OverlayAnchor {
    /// Full-bleed `Z0` background layer (`Position::Absolute`, `inset: 0`, `100% x 100%`).
    FullBleedZ0,
    /// Floating `Z1` pod anchored to top-left with `section_gap` (`24px`) margin.
    TopLeft,
    /// Floating `Z1` pod anchored to top-right with `section_gap` (`24px`) margin.
    TopRight,
    /// Floating `Z1` pod anchored to right-center with `section_gap` (`24px`) margin.
    RightCenter,
    /// Floating `Z1` pod centered along the bottom edge with `section_gap` (`24px`) margin.
    BottomCenter,
    /// Floating `Z1` pod centered along the bottom edge while clearing the `BottomRight` Live `PiP`.
    BottomCenterWithPip,
    /// Floating `Z1` pod anchored to bottom-right with `section_gap` (`24px`) margin.
    BottomRight,
}

impl OverlayAnchor {
    /// Returns the [`ZLayer`] associated with this overlay anchor.
    #[must_use]
    pub const fn z_layer(self) -> ZLayer {
        match self {
            Self::FullBleedZ0 => ZLayer::StageBackground,
            Self::TopLeft
            | Self::TopRight
            | Self::RightCenter
            | Self::BottomCenter
            | Self::BottomCenterWithPip
            | Self::BottomRight => ZLayer::Chrome,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{OverlayAnchor, ZLayer};

    #[test]
    fn maps_overlay_anchors_to_expected_z_layers() {
        assert_eq!(
            OverlayAnchor::FullBleedZ0.z_layer(),
            ZLayer::StageBackground
        );
        for anchor in [
            OverlayAnchor::TopLeft,
            OverlayAnchor::TopRight,
            OverlayAnchor::RightCenter,
            OverlayAnchor::BottomCenter,
            OverlayAnchor::BottomCenterWithPip,
            OverlayAnchor::BottomRight,
        ] {
            assert_eq!(anchor.z_layer(), ZLayer::Chrome);
        }
        assert!(ZLayer::StageBackground < ZLayer::Chrome);
    }
}
