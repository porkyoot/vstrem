//! Pure functional core simulation for `vstrem` (zero I/O, zero `async`, zero system clock).

pub mod avatar;
pub mod camera;
pub mod camera_framing;
pub mod environment;
pub mod expression;
pub mod facial;
pub mod gizmo;
pub mod gizmo_drag;
pub mod lighting;
pub mod motion;
pub mod particle_synth;
pub mod peripheral;
pub mod physics;
pub mod pointer;
pub mod props;
pub mod reducer;
pub mod spring;
pub mod spring_response;
pub mod stage_diff;
mod stage_diff_subsystems;
pub mod stage_fx;
pub mod staging;
pub mod staging_dispatch;
pub mod studio;
pub mod tracking;
mod tracking_tuning;

pub use reducer::reduce;
pub use stage_diff::StageDiff;
pub use staging::BroadcastStore;
pub use staging_dispatch::{
    dispatch_event, dispatch_realtime_event, dispatch_to_live, is_realtime_tracking_event,
};
