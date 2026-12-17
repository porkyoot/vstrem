//! Plane 1 (`Fond`) Fluent i18n keys for Destination 5 — `Props & FX` (`screen-12`..`13`).

define_i18n_enum! {
    /// Strongly typed Fluent keys for Destination 5 (`Props & FX`, screens `12`..`13`).
    pub enum PropsFxI18nKey {
        /// Stage 3D overlay badge: Combined Move + Scale Bone Gizmo (`screen-12`).
        StageOverlayPropGizmo => "props-stage-overlay-gizmo",
        /// Stage 3D overlay badge: Wireframe Particle Emitter Volume (`screen-13`).
        StageOverlayParticleEmitter => "fx-stage-overlay-emitter",
        /// Props & FX sub-tab: Props & Anchors (`screen-12`).
        TabPropsAnchors => "props-tab-anchors",
        /// Props & FX sub-tab: Particle FX Creator (`screen-13`).
        TabParticleFx => "props-tab-particle-fx",
        /// Screen 12: Import .GLB / Prop CTA button.
        PropsImportGlb => "props-import-glb",
        /// Screen 12: Prop thumbnail 1 (Glasses).
        PropsThumbGlasses => "props-thumb-glasses",
        /// Screen 12: Prop thumbnail 2 (Headphones).
        PropsThumbHeadphones => "props-thumb-headphones",
        /// Screen 12: Prop thumbnail 3 (Desk Mic).
        PropsThumbMic => "props-thumb-mic",
        /// Screen 12: Prop thumbnail 4 (Plushie).
        PropsThumbPlushie => "props-thumb-plushie",
        /// Screen 12: Bone anchor `RightHand`.
        PropsAnchorRightHand => "props-anchor-right-hand",
        /// Screen 12: Bone anchor Head.
        PropsAnchorHead => "props-anchor-head",
        /// Screen 12: Bone anchor Chest.
        PropsAnchorChest => "props-anchor-chest",
        /// Screen 12: Anchor World Space.
        PropsAnchorWorldSpace => "props-anchor-world-space",
        /// Screen 12: Physics lag / inertia switch.
        PropsPhysicsLag => "props-physics-lag",
        /// Screen 12: Gizmo mode Move.
        PropsGizmoMove => "props-gizmo-move",
        /// Screen 12: Gizmo mode Scale.
        PropsGizmoScale => "props-gizmo-scale",
        /// Screen 12: Gizmo mode Move + Scale.
        PropsGizmoMoveScale => "props-gizmo-move-scale",
        /// Screen 12: Uniform Prop Scale slider.
        PropsUniformScale => "props-uniform-scale",
        /// Screen 12: Offset X readout.
        PropsOffsetX => "props-offset-x",
        /// Screen 12: Offset Y readout.
        PropsOffsetY => "props-offset-y",
        /// Screen 12: Offset Z readout.
        PropsOffsetZ => "props-offset-z",
        /// Screen 13: Preset Soap Bubbles.
        FxPresetSoapBubbles => "fx-preset-soap-bubbles",
        /// Screen 13: Preset Confetti.
        FxPresetConfetti => "fx-preset-confetti",
        /// Screen 13: Preset Star Aura.
        FxPresetStarAura => "fx-preset-star-aura",
        /// Screen 13: Module 1 card title (Emission & Lifetime).
        FxCardEmission => "fx-card-emission",
        /// Screen 13: Emission mode Continuous Loop.
        FxModeContinuous => "fx-mode-continuous",
        /// Screen 13: Emission mode One-Shot Burst.
        FxModeOneShot => "fx-mode-one-shot",
        /// Screen 13: Emitter shape Cone.
        FxShapeCone => "fx-shape-cone",
        /// Screen 13: Emitter shape Sphere.
        FxShapeSphere => "fx-shape-sphere",
        /// Screen 13: Emitter shape Box.
        FxShapeBox => "fx-shape-box",
        /// Screen 13: Emission rate slider.
        FxEmissionRate => "fx-emission-rate",
        /// Screen 13: Lifetime slider.
        FxLifetime => "fx-lifetime",
        /// Screen 13: Lifetime jitter slider.
        FxLifetimeJitter => "fx-lifetime-jitter",
        /// Screen 13: Module 2 card title (Motion & Forces).
        FxCardMotion => "fx-card-motion",
        /// Screen 13: Start speed slider.
        FxStartSpeed => "fx-start-speed",
        /// Screen 13: Gravity / Buoyancy slider (`-g..+g`).
        FxGravityBuoyancy => "fx-gravity-buoyancy",
        /// Screen 13: Orbital force direction sphere.
        FxOrbitalForce => "fx-orbital-force",
        /// Screen 13: Air drag slider.
        FxAirDrag => "fx-air-drag",
        /// Screen 13: Module 3 card title (Color & Size Over Time).
        FxCardAppearance => "fx-card-appearance",
        /// Screen 13: Color mode Fixed.
        FxColorFixed => "fx-color-fixed",
        /// Screen 13: Color mode Over Time A->B.
        FxColorOverTime => "fx-color-over-time",
        /// Screen 13: Color mode Random.
        FxColorRandom => "fx-color-random",
        /// Screen 13: Size Over Time curve editor.
        FxSizeOverTime => "fx-size-over-time",
        /// Screen 13: Test Burst / Replay pill CTA.
        FxTestBurstReplay => "fx-test-burst-replay",
        /// Screen 13: Active particle counter badge.
        FxActiveCount => "fx-active-count",
    }
}

#[cfg(test)]
mod tests {
    use super::PropsFxI18nKey;

    #[test]
    fn props_fx_keys_map_to_non_empty_kebab_ids() {
        assert_ne!(PropsFxI18nKey::ALL, []);
        for &key in PropsFxI18nKey::ALL {
            assert_ne!(key.ftl_id(), "");
        }
    }
}
