//! Real-time input adapters: OSC/VMC UDP, `gilrs` gamepad, anonymized `evdev` rig, screen color.

pub mod evdev_rig;
pub mod gamepad;
pub mod osc_udp;
pub mod screen_color;
pub mod v4l2_capture;
pub mod webcam;

pub use self::evdev_rig::{EvdevZoneAdapter, classify_key_code, classify_mouse_button};
pub use self::gamepad::{GamepadAdapter, RawGamepadInput, build_gamepad_snapshot};
pub use self::osc_udp::{run_osc_udp_listener, run_osc_udp_listener_on};
pub use self::screen_color::{ScreenColorSampler, average_rgba_to_lab};
pub use self::v4l2_capture::{V4l2CameraStream, V4l2RawFrame, decode_v4l2_pixels};
pub use self::webcam::{CameraDeviceInfo, WebcamCapture, WebcamFrame, list_capture_cameras};
