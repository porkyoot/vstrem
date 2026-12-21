//! Real-time input adapters: OSC/VMC UDP, `gilrs` gamepad, anonymized `evdev` rig, screen color, and `V4L2`.

#[cfg(feature = "video-capture")]
pub mod cam_relay;
#[cfg(feature = "desktop-input")]
pub mod evdev_rig;
#[cfg(feature = "desktop-input")]
pub mod gamepad;
#[cfg(feature = "osc")]
pub mod osc_udp;
#[cfg(feature = "desktop-input")]
pub mod screen_color;
#[cfg(feature = "video-capture")]
pub mod v4l2_capture;
#[cfg(feature = "video-capture")]
pub mod v4l2_lock;
#[cfg(feature = "video-capture")]
mod v4l2_pixels;
#[cfg(feature = "video-capture")]
pub mod webcam;
#[cfg(feature = "video-capture")]
pub mod webcam_discovery;

#[cfg(feature = "video-capture")]
pub use self::cam_relay::{CamdFrameRelay, fetch_relay_frame, probe_relay_socket};
#[cfg(feature = "desktop-input")]
pub use self::evdev_rig::{EvdevZoneAdapter, classify_key_code, classify_mouse_button};
#[cfg(feature = "desktop-input")]
pub use self::gamepad::{GamepadAdapter, RawGamepadInput, build_gamepad_snapshot};
#[cfg(feature = "osc")]
pub use self::osc_udp::{run_osc_udp_listener, run_osc_udp_listener_on};
#[cfg(feature = "desktop-input")]
pub use self::screen_color::{ScreenColorSampler, average_rgba_to_lab};
#[cfg(feature = "video-capture")]
pub use self::v4l2_capture::{V4l2CameraStream, V4l2RawFrame, decode_v4l2_pixels};
#[cfg(feature = "video-capture")]
pub use self::v4l2_lock::{V4l2DeviceLock, camera_runtime_dir, default_cam_relay_socket};
#[cfg(feature = "video-capture")]
pub use self::webcam::{
    CameraDeviceInfo, WebcamCapture, WebcamCaptureMode, WebcamFrame, list_capture_cameras,
};
