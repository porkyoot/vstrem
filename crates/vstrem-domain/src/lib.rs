//! Pure algebraic domain types, events, effects, and `I18nKey` identifiers for `vstrem`.

mod app;
mod arkit;
mod camera;
mod environment;
mod error;
mod events;
mod expression;
mod i18n;
mod motion;
mod peripheral;
mod pointer;
mod primitives;
mod rng;
mod stage;
mod vrm;

pub use app::AppState;
pub use arkit::ArkitBlendshape;
pub use camera::{
    AspectRatioPreset, CameraPreset, CameraPresetSlot, CameraVelocity, StageCameraState,
};
pub use environment::{
    LightingState, ScreenColorSync, ThreePointLight, TimedFlash, WindPhysicsState,
};
pub use error::DomainError;
pub use events::{AppEffect, AppEvent};
pub use expression::{AutoBlinkMode, EmotionPreset, ExpressionState, WinkState};
pub use i18n::I18nKey;
pub use motion::{MotionState, OscStatus};
pub use peripheral::{
    GamepadSnapshot, HandIkTargets, KeyboardZone, MouseZone, PeripheralMode, PeripheralRigState,
};
pub use pointer::{PointerDensityMode, PointerPressPhase, PointerState};
pub use primitives::{DeltaTime, FovDegrees, SignedUnitFloat, UnitFloat};
pub use rng::RngState;
pub use stage::{
    AttachedProp, AttachedPropState, PropSlot, StageFxInstance, StageFxKind, StageFxState,
};
pub use vrm::{AvatarAssetPath, HumanoidBone, SpringBoneChain, VrmMetadata, VrmVersion};
