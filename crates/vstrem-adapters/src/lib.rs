//! Imperative shell adapters (VRM 0.x/1.0, `wgpu`, `PipeWire`, OSC/VMC, `gilrs`, `evdev`) for `vstrem`.

pub mod error;
#[cfg(any(feature = "video-capture", feature = "osc", feature = "desktop-input"))]
pub mod input;
#[cfg(feature = "pipewire-out")]
pub mod pipewire_out;
#[cfg(feature = "pipewire-out")]
mod pipewire_pod;
#[cfg(feature = "pipewire-out")]
mod pipewire_thread;
pub mod png_encode;
#[cfg(feature = "wgpu-renderer")]
pub mod renderer;
#[cfg(feature = "egui-painter")]
pub mod ui_painter;
#[cfg(feature = "wgpu-renderer")]
pub mod vrm;

pub use self::error::AdapterError;
#[cfg(feature = "video-capture")]
pub use self::input::{
    CamdFrameRelay, CameraDeviceInfo, V4l2CameraStream, V4l2DeviceLock, V4l2RawFrame,
    WebcamCapture, WebcamCaptureMode, WebcamFrame, decode_v4l2_pixels, default_cam_relay_socket,
    list_capture_cameras,
};
#[cfg(feature = "desktop-input")]
pub use self::input::{
    EvdevZoneAdapter, GamepadAdapter, RawGamepadInput, ScreenColorSampler, average_rgba_to_lab,
};
#[cfg(feature = "osc")]
pub use self::input::{run_osc_udp_listener, run_osc_udp_listener_on};
#[cfg(feature = "pipewire-out")]
pub use self::pipewire_out::{
    PipeWireConfig, PipeWireProbe, PipeWireTransportMode, PipeWireVideoSink,
    negotiate_transport_mode,
};
pub use self::png_encode::encode_rgba_png;
#[cfg(feature = "wgpu-renderer")]
pub use self::renderer::{
    AcquiredGpuDevice, BONE_GIZMO_RADIUS_M, OffscreenTargets, PROP_GIZMO_AXIS_LEN_M,
    PreviewBlitResources, RenderConfig, RenderPassOptions, RenderedFrame, VrmRenderer,
    acquire_gpu_device_blocking, active_prop_world_center, aligned_rgba_bytes_per_row,
    avatar_gizmo_scale, block_on_wgpu, build_surface_config, compute_camera_matrices,
    create_offscreen_targets, readback_offscreen_rgba, request_adapter_and_device,
    request_best_adapter, resolve_bone_world,
};
#[cfg(feature = "wgpu-renderer")]
pub use self::vrm::{
    LoadedVrmAsset, build_asymmetric_calibration_vrm, build_synthetic_vrm_glb, load_vrm_bytes,
    load_vrm_file,
};
