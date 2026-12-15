//! Library modules for the `vstrem` runtime daemon (IPC, OSC, `wgpu`, `PipeWire`, preview).

pub mod actor;
mod actor_ops;
pub mod preview;
mod preview_gpu;
pub mod runtime;
pub mod server;
