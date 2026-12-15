//! Pure functional core simulation for `vstrem` (zero I/O, zero `async`, zero system clock).

pub mod avatar;
pub mod camera;
pub mod environment;
pub mod expression;
pub mod lighting;
pub mod motion;
pub mod peripheral;
pub mod physics;
pub mod pointer;
pub mod props;
pub mod reducer;
pub mod stage_fx;

pub use reducer::reduce;
