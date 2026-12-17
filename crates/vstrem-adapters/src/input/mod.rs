//! Real-time input adapters: OSC/VMC UDP, `gilrs` gamepad, anonymized `evdev` rig, screen color.

pub mod evdev_rig;
pub mod gamepad;
pub mod osc_udp;
pub mod osc_vmc;
pub mod osc_vmc_encode;
pub mod osc_vrcft;
pub mod screen_color;
pub mod webcam;

pub use self::evdev_rig::{EvdevZoneAdapter, classify_key_code, classify_mouse_button};
pub use self::gamepad::{GamepadAdapter, RawGamepadInput, build_gamepad_snapshot};
pub use self::osc_udp::{run_osc_udp_listener, run_osc_udp_listener_on};
pub use self::osc_vmc::{
    DEFAULT_OSC_PORT, decode_osc_packet, decode_vmc_bytes, decode_vmc_message, decode_vmc_packet,
    decode_vrcft_and_vmc_packet,
};
pub use self::osc_vmc_encode::{encode_vmc_frame, encode_vmc_frame_bytes};
pub use self::osc_vrcft::{decode_vrcft_v2_message, parse_vrcft_v2_param};
pub use self::screen_color::{ScreenColorSampler, average_rgba_to_lab};
pub use self::webcam::{CameraDeviceInfo, WebcamCapture, WebcamFrame, list_capture_cameras};
