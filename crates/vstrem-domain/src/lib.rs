//! Pure algebraic domain types, events, and effects for `vstrem`.

mod app;
mod arkit;
mod arkit_array;
mod arkit_names;
mod avatar_bounds;
mod avatar_library;
mod camera;
mod environment;
mod error;
mod events;
mod expression;
mod facial;
mod humanoid_bone;
mod motion;
mod navigation;
mod particles;
mod peripheral;
mod pointer;
mod primitives;
mod rng;
mod shader;
mod shell;
mod spring1d;
mod stage;
mod studio;
mod studio_modes;
mod system;
mod tracked_frame;
mod tracking;
mod unit_quat;
mod vrcft;
mod vrm;

pub use {
    app::AppState,
    arkit::ArkitBlendshape,
    arkit_array::{BlendshapeArray, MorphMask},
    avatar_bounds::AvatarBounds,
    avatar_library::{AvatarCatalogEntry, AvatarLibraryState},
    camera::{
        AspectRatioPreset, CameraPreset, CameraPresetSlot, CameraProjection, CameraVelocity,
        StageCameraState,
    },
    environment::{LightingState, ScreenColorSync, ThreePointLight, TimedFlash, WindPhysicsState},
    error::DomainError,
    events::{AppEffect, AppEvent, TelemetryEvent},
    expression::{AutoBlinkMode, EmotionPreset, ExpressionState, WinkState},
    facial::{
        FacialRigCapability, TrackingProfile, TrackingProtocol, UnifiedFacialState, VrcftParam,
    },
    motion::{CalibrationOffset, MotionState, OscStatus},
    navigation::{
        AmbianceSubView, AvatarSubView, FaceSubView, NavDestination, PropsFxSubView, StudioRoute,
    },
    particles::{
        ParticleAppearanceModule, ParticleColorMode, ParticleEmissionModule, ParticleEmitMode,
        ParticleEmitterShape, ParticleFxPreset, ParticleMotionModule,
    },
    peripheral::{
        GamepadSnapshot, HandIkTargets, KeyboardZone, MouseZone, PeripheralMode, PeripheralRigState,
    },
    pointer::{PointerDensityMode, PointerPressPhase, PointerState},
    primitives::{DeltaTime, FovDegrees, SignedUnitFloat, UnitFloat},
    rng::RngState,
    shader::{MToonShaderParams, MToonShaderPreset, ShaderPipelineMode},
    shell::{
        PipAnchorCorner, RailShellState, ShaderDebugView, StagingAction, ThemeMode, TurntableState,
    },
    spring1d::Spring1D,
    stage::{
        AttachedProp, AttachedPropState, PropSlot, StageFxInstance, StageFxKind, StageFxState,
    },
    studio::{
        GhostThreshold, SphericalDirection, SpringBoneGroup, SymmetricBoneOffset,
        ThresholdComparator,
    },
    studio_modes::{
        BoneGizmoMode, ExpressionBlendMode, FaceCameraSource, OcularClamps, PropGizmoMode,
    },
    system::{PipeWireTransportMode, SystemRuntimeConfig, VramTextureCap},
    tracking::{
        GazeMode, OscChannel, OscChannelMask, TrackedFaceFrame, TrackingTuning, blendshape_index,
    },
    unit_quat::UnitQuat,
    vrm::{AvatarAssetPath, HumanoidBone, SpringBoneChain, VrmMetadata, VrmVersion},
};
