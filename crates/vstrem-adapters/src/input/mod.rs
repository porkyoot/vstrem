//! Real-time input adapters: OSC/VMC UDP, `gilrs` gamepad, anonymized `evdev` rig, screen color.

pub mod evdev_rig;
pub mod gamepad;
pub mod osc_udp;
pub mod osc_vmc;
pub mod screen_color;

pub use self::evdev_rig::{EvdevZoneAdapter, classify_key_code, classify_mouse_button};
pub use self::gamepad::{GamepadAdapter, RawGamepadInput, build_gamepad_snapshot};
pub use self::osc_udp::run_osc_udp_listener;
pub use self::osc_vmc::{
    DEFAULT_OSC_PORT, decode_vmc_bytes, decode_vmc_message, decode_vmc_packet,
};
pub use self::screen_color::{ScreenColorSampler, average_rgba_to_lab};
