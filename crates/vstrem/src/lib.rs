//! Library modules for the `vstrem` runtime daemon (IPC, OSC, `wgpu`, `PipeWire`, Studio GUI).

pub mod actor;
mod actor_ops;
mod egui_wgpu_init;
mod egui_wgpu_present;
pub mod runtime;
pub mod server;
pub mod storybook;
mod storybook_args;
pub mod storybook_routes;
mod storybook_slugs;
pub mod studio_driver;
mod studio_driver_init;
mod studio_driver_pass;
pub mod studio_events;
mod studio_events_ambiance;
mod studio_events_face;
mod studio_events_pages;
mod studio_events_types;
pub mod studio_gpu;
pub mod studio_input;
mod studio_input_keys;
mod studio_input_types;
mod studio_input_viewport;
pub mod studio_screen;
pub mod studio_window;
mod studio_winit_input;
