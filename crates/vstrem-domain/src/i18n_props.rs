//! Plane 1 (`Fond`) Fluent i18n keys for Destination 5 — `Props & FX` (`screen-12`..`13`).

use serde::{Deserialize, Serialize};

/// Strongly typed Fluent keys for Destination 5 (`Props & FX`, screens `12`..`13`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PropsFxI18nKey {
    /// Stage 3D overlay badge: Combined Move + Scale Bone Gizmo (`screen-12`).
    StageOverlayPropGizmo,
    /// Stage 3D overlay badge: Wireframe Particle Emitter Volume (`screen-13`).
    StageOverlayParticleEmitter,
    /// Props & FX sub-tab: Props & Anchors (`screen-12`).
    TabPropsAnchors,
    /// Props & FX sub-tab: Particle FX Creator (`screen-13`).
    TabParticleFx,
    /// Screen 12: Import .GLB / Prop CTA button.
    PropsImportGlb,
    /// Screen 12: Prop thumbnail 1 (Glasses).
    PropsThumbGlasses,
    /// Screen 12: Prop thumbnail 2 (Headphones).
    PropsThumbHeadphones,
    /// Screen 12: Prop thumbnail 3 (Desk Mic).
    PropsThumbMic,
    /// Screen 12: Prop thumbnail 4 (Plushie).
    PropsThumbPlushie,
    /// Screen 12: Bone anchor `RightHand`.
    PropsAnchorRightHand,
    /// Screen 12: Bone anchor Head.
    PropsAnchorHead,
    /// Screen 12: Bone anchor Chest.
    PropsAnchorChest,
    /// Screen 12: Anchor World Space.
    PropsAnchorWorldSpace,
    /// Screen 12: Physics lag / inertia switch.
    PropsPhysicsLag,
    /// Screen 12: Gizmo mode Move.
    PropsGizmoMove,
    /// Screen 12: Gizmo mode Scale.
    PropsGizmoScale,
    /// Screen 12: Gizmo mode Move + Scale.
    PropsGizmoMoveScale,
    /// Screen 12: Uniform Prop Scale slider.
    PropsUniformScale,
    /// Screen 12: Offset X readout.
    PropsOffsetX,
    /// Screen 12: Offset Y readout.
    PropsOffsetY,
    /// Screen 12: Offset Z readout.
    PropsOffsetZ,
    /// Screen 13: Preset Soap Bubbles.
    FxPresetSoapBubbles,
    /// Screen 13: Preset Confetti.
    FxPresetConfetti,
    /// Screen 13: Preset Star Aura.
    FxPresetStarAura,
    /// Screen 13: Module 1 card title (Emission & Lifetime).
    FxCardEmission,
    /// Screen 13: Emission mode Continuous Loop.
    FxModeContinuous,
    /// Screen 13: Emission mode One-Shot Burst.
    FxModeOneShot,
    /// Screen 13: Emitter shape Cone.
    FxShapeCone,
    /// Screen 13: Emitter shape Sphere.
    FxShapeSphere,
    /// Screen 13: Emitter shape Box.
    FxShapeBox,
    /// Screen 13: Emission rate slider.
    FxEmissionRate,
    /// Screen 13: Lifetime slider.
    FxLifetime,
    /// Screen 13: Lifetime jitter slider.
    FxLifetimeJitter,
    /// Screen 13: Module 2 card title (Motion & Forces).
    FxCardMotion,
    /// Screen 13: Start speed slider.
    FxStartSpeed,
    /// Screen 13: Gravity / Buoyancy slider (`-g..+g`).
    FxGravityBuoyancy,
    /// Screen 13: Orbital force direction sphere.
    FxOrbitalForce,
    /// Screen 13: Air drag slider.
    FxAirDrag,
    /// Screen 13: Module 3 card title (Color & Size Over Time).
    FxCardAppearance,
    /// Screen 13: Color mode Fixed.
    FxColorFixed,
    /// Screen 13: Color mode Over Time A->B.
    FxColorOverTime,
    /// Screen 13: Color mode Random.
    FxColorRandom,
    /// Screen 13: Size Over Time curve editor.
    FxSizeOverTime,
    /// Screen 13: Test Burst / Replay pill CTA.
    FxTestBurstReplay,
    /// Screen 13: Active particle counter badge.
    FxActiveCount,
}

impl PropsFxI18nKey {
    /// Complete key-to-Fluent-ID lookup table for `Props & FX`.
    pub const ENTRIES: &[(Self, &str)] = &[
        (Self::StageOverlayPropGizmo, "props-stage-overlay-gizmo"),
        (
            Self::StageOverlayParticleEmitter,
            "fx-stage-overlay-emitter",
        ),
        (Self::TabPropsAnchors, "props-tab-anchors"),
        (Self::TabParticleFx, "props-tab-particle-fx"),
        (Self::PropsImportGlb, "props-import-glb"),
        (Self::PropsThumbGlasses, "props-thumb-glasses"),
        (Self::PropsThumbHeadphones, "props-thumb-headphones"),
        (Self::PropsThumbMic, "props-thumb-mic"),
        (Self::PropsThumbPlushie, "props-thumb-plushie"),
        (Self::PropsAnchorRightHand, "props-anchor-right-hand"),
        (Self::PropsAnchorHead, "props-anchor-head"),
        (Self::PropsAnchorChest, "props-anchor-chest"),
        (Self::PropsAnchorWorldSpace, "props-anchor-world-space"),
        (Self::PropsPhysicsLag, "props-physics-lag"),
        (Self::PropsGizmoMove, "props-gizmo-move"),
        (Self::PropsGizmoScale, "props-gizmo-scale"),
        (Self::PropsGizmoMoveScale, "props-gizmo-move-scale"),
        (Self::PropsUniformScale, "props-uniform-scale"),
        (Self::PropsOffsetX, "props-offset-x"),
        (Self::PropsOffsetY, "props-offset-y"),
        (Self::PropsOffsetZ, "props-offset-z"),
        (Self::FxPresetSoapBubbles, "fx-preset-soap-bubbles"),
        (Self::FxPresetConfetti, "fx-preset-confetti"),
        (Self::FxPresetStarAura, "fx-preset-star-aura"),
        (Self::FxCardEmission, "fx-card-emission"),
        (Self::FxModeContinuous, "fx-mode-continuous"),
        (Self::FxModeOneShot, "fx-mode-one-shot"),
        (Self::FxShapeCone, "fx-shape-cone"),
        (Self::FxShapeSphere, "fx-shape-sphere"),
        (Self::FxShapeBox, "fx-shape-box"),
        (Self::FxEmissionRate, "fx-emission-rate"),
        (Self::FxLifetime, "fx-lifetime"),
        (Self::FxLifetimeJitter, "fx-lifetime-jitter"),
        (Self::FxCardMotion, "fx-card-motion"),
        (Self::FxStartSpeed, "fx-start-speed"),
        (Self::FxGravityBuoyancy, "fx-gravity-buoyancy"),
        (Self::FxOrbitalForce, "fx-orbital-force"),
        (Self::FxAirDrag, "fx-air-drag"),
        (Self::FxCardAppearance, "fx-card-appearance"),
        (Self::FxColorFixed, "fx-color-fixed"),
        (Self::FxColorOverTime, "fx-color-over-time"),
        (Self::FxColorRandom, "fx-color-random"),
        (Self::FxSizeOverTime, "fx-size-over-time"),
        (Self::FxTestBurstReplay, "fx-test-burst-replay"),
        (Self::FxActiveCount, "fx-active-count"),
    ];

    /// Returns the canonical Fluent ID for this key.
    #[must_use]
    pub fn ftl_id(self) -> &'static str {
        Self::ENTRIES
            .iter()
            .find_map(|(k, id)| if *k == self { Some(*id) } else { None })
            .unwrap_or("unknown")
    }
}

#[cfg(test)]
mod tests {
    use super::PropsFxI18nKey;

    #[test]
    fn props_fx_entries_round_trip() {
        for &(k, id) in PropsFxI18nKey::ENTRIES {
            assert_eq!(k.ftl_id(), id);
        }
    }
}
