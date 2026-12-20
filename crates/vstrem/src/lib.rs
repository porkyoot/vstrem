//! Library modules for the `vstrem` runtime daemon (IPC, OSC, `wgpu`, `PipeWire`, preview).

pub mod actor;
mod actor_ops;
mod egui_wgpu_init;
mod egui_wgpu_present;
pub mod preview;
mod preview_cam;
mod preview_gpu;
mod preview_viewport;
pub mod runtime;
pub mod server;
pub mod storybook;
mod storybook_args;
pub mod storybook_routes;
mod storybook_slugs;
pub mod studio_events;
mod studio_events_ambiance;
mod studio_events_face;
mod studio_events_pages;
mod studio_events_types;
mod studio_gpu;
pub mod studio_screen;
pub mod studio_window;
