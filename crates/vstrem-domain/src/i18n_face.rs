//! Plane 1 (`Fond`) Fluent i18n keys for Destination 3 — `Face` (`screen-06`..`08`).

use serde::{Deserialize, Serialize};

/// Strongly typed Fluent keys for Destination 3 (`Face`, screens `06`..`08`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FaceI18nKey {
    /// Stage 3D overlay badge: 16:9 Live Camera Face Mesh.
    StageOverlayFaceMesh,
    /// Stage 3D overlay badge: Close-Up Gaze Convergence Reticle.
    StageOverlayFaceGaze,
    /// Stage 3D overlay badge: Expression Transition Morph Preview.
    StageOverlayFaceSpring,
    /// Face sub-tab: Camera & Thresholds (`screen-06`).
    TabCameraThresholds,
    /// Face sub-tab: Eyes & Blink (`screen-07`).
    TabEyesBlink,
    /// Face sub-tab: Transitions & Spring (`screen-08`).
    TabTransitionsSpring,
    /// Screen 06: Calibrate Neutral Pose CTA.
    CalibrateNeutral,
    /// Screen 06: Global Tracking Sensitivity slider.
    GlobalSensitivity,
    /// Screen 06/08: Expression Joy.
    ExprJoy,
    /// Screen 06/08: Expression Surprised.
    ExprSurprised,
    /// Screen 06/08: Expression Angry.
    ExprAngry,
    /// Screen 06/08: Expression Smirk.
    ExprSmirk,
    /// Screen 06: Ghost-threshold rule Brow Inner Up.
    RuleBrowInnerUp,
    /// Screen 06: Ghost-threshold rule Jaw Open.
    RuleJawOpen,
    /// Screen 06: Disable Blinking During This Expression switch.
    DisableBlinkExpr,
    /// Screen 06: Camera source Webcam 1080p.
    CameraSourceWebcam,
    /// Screen 06: Camera source VMC / OSC.
    CameraSourceVmc,
    /// Screen 07: Eye gaze mode Camera.
    GazeCamera,
    /// Screen 07: Eye gaze mode Cursor.
    GazeCursor,
    /// Screen 07: Eye gaze mode Micro-Saccades.
    GazeMicroSaccades,
    /// Screen 07: Pupil Range & Clamp slider.
    PupilClamp,
    /// Screen 07: Automatic Natural Blink switch.
    AutoNaturalBlink,
    /// Screen 07: Blink Interval slider.
    BlinkInterval,
    /// Screen 07: Blink Closing / Opening Speed slider.
    BlinkSpeed,
    /// Screen 07: Independent Wink Lock switch.
    IndependentWinkLock,
    /// Screen 07: VRM `BlinkLeft` clamp slider.
    ClampBlinkLeft,
    /// Screen 07: VRM `BlinkRight` clamp slider.
    ClampBlinkRight,
    /// Screen 07: VRM `LookUp / LookDown` clamp slider.
    ClampLookUpDown,
    /// Screen 08: Additive (`+`) blend mode.
    BlendAdditive,
    /// Screen 08: Multiplicative (`×`) blend mode.
    BlendMultiplicative,
    /// Screen 08: Exclusive blend mode.
    BlendExclusive,
    /// Screen 08: Global Mixer Sensitivity slider.
    MixerSensitivity,
    /// Screen 08: Attack Stiffness slider.
    AttackStiffness,
    /// Screen 08: Release Damping slider.
    ReleaseDamping,
    /// Screen 08: Test Transition Loop pill.
    TestTransitionLoop,
}

impl FaceI18nKey {
    /// Complete key-to-Fluent-ID table for Destination 3 (`Face`).
    pub const ENTRIES: &[(Self, &str)] = &[
        (Self::StageOverlayFaceMesh, "stage-overlay-face-mesh"),
        (Self::StageOverlayFaceGaze, "stage-overlay-face-gaze"),
        (Self::StageOverlayFaceSpring, "stage-overlay-face-spring"),
        (Self::TabCameraThresholds, "face-tab-camera-thresholds"),
        (Self::TabEyesBlink, "face-tab-eyes-blink"),
        (Self::TabTransitionsSpring, "face-tab-transitions-spring"),
        (Self::CalibrateNeutral, "face-calibrate-neutral"),
        (Self::GlobalSensitivity, "face-global-sensitivity"),
        (Self::ExprJoy, "face-expr-joy"),
        (Self::ExprSurprised, "face-expr-surprised"),
        (Self::ExprAngry, "face-expr-angry"),
        (Self::ExprSmirk, "face-expr-smirk"),
        (Self::RuleBrowInnerUp, "face-rule-brow-inner-up"),
        (Self::RuleJawOpen, "face-rule-jaw-open"),
        (Self::DisableBlinkExpr, "face-disable-blink-expr"),
        (Self::CameraSourceWebcam, "face-camera-source-webcam"),
        (Self::CameraSourceVmc, "face-camera-source-vmc"),
        (Self::GazeCamera, "face-gaze-camera"),
        (Self::GazeCursor, "face-gaze-cursor"),
        (Self::GazeMicroSaccades, "face-gaze-micro-saccades"),
        (Self::PupilClamp, "face-pupil-clamp"),
        (Self::AutoNaturalBlink, "face-auto-natural-blink"),
        (Self::BlinkInterval, "face-blink-interval"),
        (Self::BlinkSpeed, "face-blink-speed"),
        (Self::IndependentWinkLock, "face-independent-wink-lock"),
        (Self::ClampBlinkLeft, "face-clamp-blink-left"),
        (Self::ClampBlinkRight, "face-clamp-blink-right"),
        (Self::ClampLookUpDown, "face-clamp-look-up-down"),
        (Self::BlendAdditive, "face-blend-additive"),
        (Self::BlendMultiplicative, "face-blend-multiplicative"),
        (Self::BlendExclusive, "face-blend-exclusive"),
        (Self::MixerSensitivity, "face-mixer-sensitivity"),
        (Self::AttackStiffness, "face-attack-stiffness"),
        (Self::ReleaseDamping, "face-release-damping"),
        (Self::TestTransitionLoop, "face-test-transition-loop"),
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
    use super::FaceI18nKey;

    #[test]
    fn face_keys_map_to_non_empty_kebab_ids() {
        for (key, expected) in FaceI18nKey::ENTRIES {
            assert_eq!(key.ftl_id(), *expected);
            assert_ne!(*expected, "");
        }
    }
}
