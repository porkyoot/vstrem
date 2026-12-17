//! Plane 1 (`Fond`) Fluent i18n keys for Destination 3 — `Face` (`screen-06`..`08`).

define_i18n_enum! {
    /// Strongly typed Fluent keys for Destination 3 (`Face`, screens `06`..`08`).
    pub enum FaceI18nKey {
        /// Stage 3D overlay badge: 16:9 Live Camera Face Mesh.
        StageOverlayFaceMesh => "stage-overlay-face-mesh",
        /// Stage 3D overlay badge: Close-Up Gaze Convergence Reticle.
        StageOverlayFaceGaze => "stage-overlay-face-gaze",
        /// Stage 3D overlay badge: Expression Transition Morph Preview.
        StageOverlayFaceSpring => "stage-overlay-face-spring",
        /// Face sub-tab: Camera & Thresholds (`screen-06`).
        TabCameraThresholds => "face-tab-camera-thresholds",
        /// Face sub-tab: Eyes & Blink (`screen-07`).
        TabEyesBlink => "face-tab-eyes-blink",
        /// Face sub-tab: Transitions & Spring (`screen-08`).
        TabTransitionsSpring => "face-tab-transitions-spring",
        /// Screen 06: Calibrate Neutral Pose CTA.
        CalibrateNeutral => "face-calibrate-neutral",
        /// Screen 06: Global Tracking Sensitivity slider.
        GlobalSensitivity => "face-global-sensitivity",
        /// Screen 06/08: Expression Joy.
        ExprJoy => "face-expr-joy",
        /// Screen 06/08: Expression Surprised.
        ExprSurprised => "face-expr-surprised",
        /// Screen 06/08: Expression Angry.
        ExprAngry => "face-expr-angry",
        /// Screen 06/08: Expression Smirk.
        ExprSmirk => "face-expr-smirk",
        /// Screen 06: Ghost-threshold rule Brow Inner Up.
        RuleBrowInnerUp => "face-rule-brow-inner-up",
        /// Screen 06: Ghost-threshold rule Jaw Open.
        RuleJawOpen => "face-rule-jaw-open",
        /// Screen 06: Disable Blinking During This Expression switch.
        DisableBlinkExpr => "face-disable-blink-expr",
        /// Screen 06: Camera source Webcam 1080p.
        CameraSourceWebcam => "face-camera-source-webcam",
        /// Screen 06: Camera source VMC / OSC.
        CameraSourceVmc => "face-camera-source-vmc",
        /// Screen 07: Eye gaze mode Camera.
        GazeCamera => "face-gaze-camera",
        /// Screen 07: Eye gaze mode Cursor.
        GazeCursor => "face-gaze-cursor",
        /// Screen 07: Eye gaze mode Micro-Saccades.
        GazeMicroSaccades => "face-gaze-micro-saccades",
        /// Screen 07: Pupil Range & Clamp slider.
        PupilClamp => "face-pupil-clamp",
        /// Screen 07: Automatic Natural Blink switch.
        AutoNaturalBlink => "face-auto-natural-blink",
        /// Screen 07: Blink Interval slider.
        BlinkInterval => "face-blink-interval",
        /// Screen 07: Blink Closing / Opening Speed slider.
        BlinkSpeed => "face-blink-speed",
        /// Screen 07: Independent Wink Lock switch.
        IndependentWinkLock => "face-independent-wink-lock",
        /// Screen 07: VRM `BlinkLeft` clamp slider.
        ClampBlinkLeft => "face-clamp-blink-left",
        /// Screen 07: VRM `BlinkRight` clamp slider.
        ClampBlinkRight => "face-clamp-blink-right",
        /// Screen 07: VRM `LookUp / LookDown` clamp slider.
        ClampLookUpDown => "face-clamp-look-up-down",
        /// Screen 08: Additive (`+`) blend mode.
        BlendAdditive => "face-blend-additive",
        /// Screen 08: Multiplicative (`×`) blend mode.
        BlendMultiplicative => "face-blend-multiplicative",
        /// Screen 08: Exclusive blend mode.
        BlendExclusive => "face-blend-exclusive",
        /// Screen 08: Global Mixer Sensitivity slider.
        MixerSensitivity => "face-mixer-sensitivity",
        /// Screen 08: Attack Stiffness slider.
        AttackStiffness => "face-attack-stiffness",
        /// Screen 08: Release Damping slider.
        ReleaseDamping => "face-release-damping",
        /// Screen 08: Test Transition Loop pill.
        TestTransitionLoop => "face-test-transition-loop",
    }
}

#[cfg(test)]
mod tests {
    use super::FaceI18nKey;

    #[test]
    fn face_keys_map_to_non_empty_kebab_ids() {
        assert_ne!(FaceI18nKey::ALL, []);
        for &key in FaceI18nKey::ALL {
            assert_ne!(key.ftl_id(), "");
        }
    }
}
