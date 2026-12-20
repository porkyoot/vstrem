//! Complete deterministic `AppState` owned by the Functional Core.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::camera::StageCameraState;
use super::environment::{LightingState, WindPhysicsState};
use super::expression::{EmotionPreset, ExpressionState};
use super::facial::UnifiedFacialState;
use super::motion::MotionState;
use super::peripheral::PeripheralRigState;
use super::stage::{AttachedPropState, StageFxState};
use super::studio::{
    AvatarLibraryState, GhostThreshold, MToonShaderParams, SpringBoneGroup, SymmetricBoneOffset,
    TrackingTuning,
};
use super::vrm::{AvatarAssetPath, HumanoidBone, VrmMetadata};

/// Complete deterministic application state owned by the Functional Core.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AppState {
    /// Loaded VRM structural metadata, if an avatar is active.
    pub avatar: Option<VrmMetadata>,
    /// Validated path to the active `.vrm` asset, if loaded.
    pub avatar_path: Option<AvatarAssetPath>,
    /// Accessibility reduced-motion flag (snaps spring transitions immediately).
    pub reduced_motion: bool,
    /// Stage orbit camera, framing ratio, and 8 preset slots.
    pub camera: StageCameraState,
    /// 6DoF pose, breathing cycle, idle sway, and OSC tracking status.
    pub motion: MotionState,
    /// 52 `ARKit` blendshapes, emotions, auto-blink, and winks.
    pub expression: ExpressionState,
    /// Canonical `VRCFaceTracking` v2 Unified Expressions & biological ocular state.
    pub facial: UnifiedFacialState,
    /// Directional wind and `SpringBone` physics configuration.
    pub wind: WindPhysicsState,
    /// CIELAB ambient, 3-point rig, screen-color sync, and timed flashes.
    pub lighting: LightingState,
    /// Bone-attached 3D props.
    pub props: AttachedPropState,
    /// Autonomous visual Stage FX alerts with deterministic TTL.
    pub stage_fx: StageFxState,
    /// Gamepad and anonymized keyboard/mouse peripheral rig.
    pub peripheral_rig: PeripheralRigState,
    /// Anti-tremor VR/Desktop pointer stabilizer and long-press state.
    pub pointer: super::pointer::PointerState,
    /// Deterministic PRNG state for auto-blink, wind gusts, and particles.
    pub rng: super::rng::RngState,
    /// Staged system, Linux media, and OSC/IPC network configuration (`screen-14`).
    pub system: super::system::SystemRuntimeConfig,
    /// Active `MToon` cel-shading, Rim Tip, and HDR emission parameters (`screen-11`).
    pub mtoon: MToonShaderParams,
    /// Symmetric 3D humanoid bone Euler offsets (`screen-04`).
    pub bone_offsets: BTreeMap<HumanoidBone, SymmetricBoneOffset>,
    /// Dynamic `SpringBone` physics group parameters (`screen-05`).
    pub spring_groups: Vec<SpringBoneGroup>,
    /// Ghost-Threshold calibration rules per emotion preset (`screen-06`).
    pub expression_thresholds: BTreeMap<EmotionPreset, GhostThreshold>,
    /// Live tracking filters, gaze mode, expression spring curve, and bone editor tuning.
    pub tracking_tuning: TrackingTuning,
    /// Active 3-module Particle FX Synthesizer preset (`screen-13`).
    pub particle_preset: super::particles::ParticleFxPreset,
    /// `.vrm` Avatar Library catalog and version filter state (`screen-02`).
    #[serde(default)]
    pub avatar_library: AvatarLibraryState,
}
