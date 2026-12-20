//! Atomic Design `pages` layer: all 14 pure studio screen compositions decoupled from Storybook.

mod ambiance_env;
mod ambiance_lighting;
mod ambiance_shader;
mod avatar_library;
mod avatar_offsets;
mod avatar_rig;
mod avatar_springs;
mod face_eyes;
mod face_spring;
mod face_tracking;
mod live;
mod live_pods;
mod props_anchors;
mod props_particles;
mod system_tui;

pub use ambiance_env::build_screen_09_ambiance_wind;
pub use ambiance_lighting::build_screen_10_ambiance_cielab_lighting;
pub use ambiance_shader::build_screen_11_ambiance_mtoon_shader;
pub use avatar_library::build_screen_02_avatar_library;
pub use avatar_offsets::build_screen_04_avatar_bone_offsets;
pub use avatar_rig::build_screen_03_avatar_osc_kalman;
pub use avatar_springs::build_screen_05_avatar_spring_bones;
pub use face_eyes::build_screen_07_face_eyes_blink;
pub use face_spring::build_screen_08_face_transitions_spring;
pub use face_tracking::build_screen_06_face_camera_thresholds;
pub use live::build_screen_01_live_studio;
pub use props_anchors::build_screen_12_props_anchors;
pub use props_particles::build_screen_13_particle_fx_creator;
pub use system_tui::build_screen_14_system_telemetry_tui;
