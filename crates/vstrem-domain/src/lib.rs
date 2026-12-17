//! Pure algebraic domain types, events, effects, and `I18nKey` identifiers for `vstrem`.

mod app;
mod arkit;
mod arkit_names;
mod camera;
mod environment;
mod error;
mod events;
mod expression;
mod facial;
mod i18n;
mod i18n_ambiance;
mod i18n_face;
mod i18n_keys;
mod i18n_pages;
mod i18n_props;
mod i18n_system;
mod motion;
mod navigation;
mod particles;
mod peripheral;
mod pointer;
mod primitives;
mod rng;
mod shader;
mod shell;
mod stage;
mod studio;
mod system;
mod vrcft;
mod vrm;

pub use {
    app::AppState,
    arkit::ArkitBlendshape,
    camera::{AspectRatioPreset, CameraPreset, CameraPresetSlot, CameraVelocity, StageCameraState},
    environment::{LightingState, ScreenColorSync, ThreePointLight, TimedFlash, WindPhysicsState},
    error::DomainError,
    events::{AppEffect, AppEvent},
    expression::{AutoBlinkMode, EmotionPreset, ExpressionState, WinkState},
    facial::{
        FacialRigCapability, TrackingProfile, TrackingProtocol, UnifiedFacialState, VrcftParam,
    },
    i18n::I18nKey,
    i18n_ambiance::AmbianceI18nKey,
    i18n_face::FaceI18nKey,
    i18n_pages::PageI18nKey,
    i18n_props::PropsFxI18nKey,
    i18n_system::SystemI18nKey,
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
    shader::{MToonShaderParams, ShaderPipelineMode},
    shell::{PipAnchorCorner, RailShellState, StagingAction, ThemeMode},
    stage::{
        AttachedProp, AttachedPropState, PropSlot, StageFxInstance, StageFxKind, StageFxState,
    },
    studio::{
        GhostThreshold, SphericalDirection, SpringBoneGroup, SymmetricBoneOffset,
        ThresholdComparator,
    },
    system::{SystemRuntimeConfig, VramTextureCap},
    vrm::{AvatarAssetPath, HumanoidBone, SpringBoneChain, VrmMetadata, VrmVersion},
};
