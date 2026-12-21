//! Pure domain events (`AppEvent`) and declarative side effects (`AppEffect`).

use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use vstrem_tokens::LabColor;

use super::arkit::ArkitBlendshape;
use super::camera::{AspectRatioPreset, CameraPresetSlot};
use super::environment::{ScreenColorSync, TimedFlash, WindPhysicsState};
use super::expression::{AutoBlinkMode, EmotionPreset, WinkState};
use super::facial::{FacialRigCapability, TrackingProfile, VrcftParam};
use super::motion::OscStatus;
use super::peripheral::{PeripheralMode, PeripheralRigState};
use super::stage::{AttachedProp, StageFxKind};
use super::vrm::{AvatarAssetPath, HumanoidBone, VrmMetadata};

/// Pure domain event fed into `vstrem_core::reduce(&AppState, AppEvent)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AppEvent {
    /// Advance all deterministic simulation subsystems by an explicit monotonic delta time.
    Tick(super::primitives::DeltaTime),
    /// Request the Imperative Shell to load a `.vrm` file from disk.
    LoadAvatarRequested(AvatarAssetPath),
    /// Register a newly loaded VRM avatar asset and its extracted metadata.
    AvatarLoaded {
        /// Validated `.vrm` asset path.
        path: AvatarAssetPath,
        /// Extracted structural VRM metadata.
        metadata: VrmMetadata,
    },
    /// Notify the core that loading the requested `.vrm` asset failed.
    AvatarLoadFailed,
    /// Toggle accessibility reduced-motion mode.
    SetReducedMotion(bool),
    /// Orbit the stage camera by delta yaw and pitch radians.
    CameraOrbit {
        /// Delta horizontal yaw in radians.
        delta_yaw: f32,
        /// Delta vertical pitch in radians.
        delta_pitch: f32,
    },
    /// Pan the stage camera look-at target in local right/up meters.
    CameraPan {
        /// Horizontal pan delta in meters.
        delta_x: f32,
        /// Vertical pan delta in meters.
        delta_y: f32,
    },
    /// Zoom the stage camera by a distance delta in meters.
    CameraZoom(f32),
    /// Set the stage camera vertical field of view.
    CameraSetFov(super::primitives::FovDegrees),
    /// Recall a saved camera preset from one of the 8 slots.
    SelectCameraPreset(CameraPresetSlot),
    /// Save the current stage camera pose into one of the 8 slots.
    SaveCameraPreset(CameraPresetSlot),
    /// Switch the stage framing aspect ratio preset.
    SetAspectRatio(AspectRatioPreset),
    /// Toggle stage camera projection between `Perspective` and `Orthographic`.
    ToggleCameraProjection,
    /// Softly reset stage camera framing to default Bust framing via spring transition.
    ResetCamera,
    /// Update the avatar's head orientation quaternion (e.g., from OSC tracking).
    SetHeadRotation(Quat),
    /// Update the avatar's neck orientation quaternion (e.g., from OSC VMC tracking).
    SetNeckRotation(Quat),
    /// Update the avatar's left eye gaze rotation quaternion.
    SetLeftEyeRotation(Quat),
    /// Update the avatar's right eye gaze rotation quaternion.
    SetRightEyeRotation(Quat),
    /// Update the avatar's 6DoF root position and rotation from OSC tracking.
    SetRootPose {
        /// World-space root translation in meters.
        position: Vec3,
        /// World-space root orientation quaternion.
        rotation: Quat,
    },
    /// Update the OSC tracking link status.
    SetOscStatus(OscStatus),
    /// Configure procedural breathing cadence (Hz) and chest-expansion amplitude.
    SetBreathing {
        /// Breathing cadence in cycles per second (Hz).
        rate_hz: f32,
        /// Chest expansion amplitude normalized to `[0.0, 1.0]`.
        amplitude: super::primitives::UnitFloat,
    },
    /// Recalibrate 6DoF pose targets and orientations back to neutral identity.
    RecalibratePose,
    /// Set the active VRM emotion preset and blend weight.
    SetEmotion {
        /// Target emotion preset.
        preset: EmotionPreset,
        /// Normalized blend weight in `[0.0, 1.0]`.
        weight: super::primitives::UnitFloat,
    },
    /// Override a single `ARKit` blendshape coefficient.
    SetBlendshape {
        /// Target `ARKit` blendshape.
        shape: ArkitBlendshape,
        /// Normalized weight in `[0.0, 1.0]`.
        weight: super::primitives::UnitFloat,
    },
    /// Set or clear a manual left/right wink override.
    SetWink(WinkState),
    /// Enable or disable deterministic auto-blink.
    SetAutoBlink(AutoBlinkMode),
    /// Ingest a `VRCFaceTracking` v2 Unified Expressions parameter value.
    SetVrcftParam {
        /// Target VRCFT v2 parameter identifier.
        param: VrcftParam,
        /// Raw incoming float value (sanitized and clamped by the core).
        value: f32,
    },
    /// Select the biological face-tracking dynamics profile (`lifelike`, `raw`, `cinematic`).
    SetTrackingProfile(TrackingProfile),
    /// Enable or disable deterministic physiological micro-saccades.
    SetTrackingSaccades(bool),
    /// Set eyelid-follows-gaze coupling strength in `[0.0, 1.0]`.
    SetEyelidCoupling(super::primitives::UnitFloat),
    /// Explicitly update the active avatar's detected facial rig capability tier.
    SetFacialRigCapability(FacialRigCapability),
    /// Replace the active wind and `SpringBone` physics configuration.
    SetWind(WindPhysicsState),
    /// Update the CIELAB ambient light color manually.
    SetAmbientLight(LabColor),
    /// Provide a freshly sampled screen-dominant color in CIELAB `L*a*b*`.
    SetScreenSample(LabColor),
    /// Enable or disable CIELAB screen-color synchronization.
    SetScreenColorSync(ScreenColorSync),
    /// Trigger a temporized CIELAB light flash.
    TriggerFlash(TimedFlash),
    /// Attach or update a bone-anchored 3D prop.
    UpsertProp(AttachedProp),
    /// Show or hide an attached 3D prop by ID.
    ToggleProp {
        /// Prop identifier.
        id: String,
        /// Desired visibility state.
        visible: bool,
    },
    /// Spawn an autonomous visual Stage FX alert with a deterministic TTL.
    SpawnStageFx {
        /// Visual effect category.
        kind: StageFxKind,
        /// CIELAB tint color.
        tint: LabColor,
        /// Time-to-live in milliseconds.
        ttl_ms: u32,
    },
    /// Clear all active autonomous Stage FX alert instances.
    ClearStageFx,
    /// Apply a new peripheral rig snapshot (gamepad + anonymized keyboard/mouse zones).
    UpdatePeripheralRig(PeripheralRigState),
    /// Override or restore automatic peripheral rig mode (`None` = auto).
    SetPeripheralMode(Option<PeripheralMode>),
    /// Switch the pointer stabilizer between Desktop (`3dp`) and VR (`8dp`) modes.
    SetPointerMode(super::pointer::PointerDensityMode),
    /// Feed a raw pointer position (`dp`) and press state into the VR/Desktop stabilizer.
    PointerInput {
        /// Raw pointer coordinates in density-independent pixels (`dp`).
        position_dp: Vec2,
        /// Whether the primary pointer button is currently pressed.
        pressed: bool,
    },
    /// Update the `MToon` cel-shading, Rim Tip, and HDR emission parameters (`screen-11`).
    SetMToonParams(super::studio::MToonShaderParams),
    /// Set or update a humanoid bone Euler rotation offset (`screen-04`).
    SetBoneOffset(super::studio::SymmetricBoneOffset),
    /// Replace the dynamic `SpringBone` physics group parameters (`screen-05`).
    SetSpringGroups(Vec<super::studio::SpringBoneGroup>),
    /// Set or update a Ghost-Threshold calibration rule for an emotion preset (`screen-06`).
    SetExpressionThreshold {
        /// Target emotion preset.
        preset: EmotionPreset,
        /// Ghost-Threshold comparator rule.
        rule: super::studio::GhostThreshold,
    },
    /// Update active OSC input channel filter mask (`screen-03`).
    SetOscChannelMask(super::studio::OscChannelMask),
    /// Update Kalman / 1-Euro smoothing strength in `[0.0, 1.0]` (`screen-03`).
    SetKalmanSmoothing(super::primitives::UnitFloat),
    /// Update global face-tracking blendshape sensitivity in `[0.0, 1.0]` (`screen-06`).
    SetTrackingSensitivity(super::primitives::UnitFloat),
    /// Select active eye-gaze control mode (`screen-07`).
    SetGazeMode(super::studio::GazeMode),
    /// Configure expression transition spring stiffness and damping ratio (`screen-08`).
    SetExpressionSpring {
        /// Spring stiffness in `[60.0, 800.0]`.
        stiffness: f32,
        /// Spring damping ratio in `[0.2, 1.8]`.
        damping_ratio: f32,
    },
    /// Toggle the `screen-08` expression transition test loop.
    ToggleTransitionLoop,
    /// Select the active humanoid bone in the offset editor (`screen-04`).
    SelectBoneOffset(HumanoidBone),
    /// Reset the Euler offset for a single humanoid bone (and its mirror twin if symmetric).
    ResetBoneOffset(HumanoidBone),
    /// Reset all humanoid bone Euler offsets back to zero (`screen-04`).
    ResetAllBoneOffsets,
}

/// Pure domain telemetry event emitted by `vstrem-core` for the Imperative Shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TelemetryEvent {
    /// VRM avatar loaded successfully.
    AvatarLoaded,
    /// VRM avatar failed to load.
    AvatarLoadFailed,
}

/// Declarative side effect returned by the Functional Core for the Imperative Shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppEffect {
    /// Request the Imperative Shell to load a `.vrm` file from disk.
    LoadVrmFromDisk(AvatarAssetPath),
    /// Upload updated pose, blendshape, lighting, and FX uniforms to `wgpu`.
    UploadGpuState,
    /// Submit the rendered transparent frame to `PipeWire` `DMA-BUF`.
    SubmitPipeWireFrame,
    /// Emit a pure domain telemetry event.
    EmitTelemetry(TelemetryEvent),
    /// Notify connected IPC / CLI / MCP / TUI subscribers of a state transition.
    NotifyIpcStateChanged,
}
