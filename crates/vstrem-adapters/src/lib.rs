//! Imperative shell adapters (VRM 0.x/1.0, `wgpu`, `PipeWire`, OSC/VMC, `gilrs`, `evdev`) for `vstrem`.

pub mod error;
pub mod input;
pub mod pipewire_out;
mod pipewire_thread;
pub mod renderer;
pub mod ui_painter;
pub mod vrm;

pub use self::error::AdapterError;
pub use self::input::{
    CameraDeviceInfo, EvdevZoneAdapter, GamepadAdapter, RawGamepadInput, ScreenColorSampler,
    V4l2CameraStream, V4l2RawFrame, WebcamCapture, WebcamFrame, average_rgba_to_lab,
    decode_v4l2_pixels, list_capture_cameras, run_osc_udp_listener, run_osc_udp_listener_on,
};
pub use self::pipewire_out::{
    PipeWireConfig, PipeWireProbe, PipeWireTransportMode, PipeWireVideoSink,
    negotiate_transport_mode,
};
pub use self::renderer::{
    AcquiredGpuDevice, BONE_GIZMO_RADIUS_M, OffscreenTargets, PROP_GIZMO_AXIS_LEN_M,
    PreviewBlitResources, RenderConfig, RenderPassOptions, RenderedFrame, VrmRenderer,
    acquire_gpu_device_blocking, active_prop_world_center, aligned_rgba_bytes_per_row,
    block_on_wgpu, build_surface_config, compute_camera_matrices, create_offscreen_targets,
    readback_offscreen_rgba, request_adapter_and_device, request_best_adapter, resolve_bone_world,
};
pub use self::vrm::{
    LoadedVrmAsset, build_asymmetric_calibration_vrm, build_synthetic_vrm_glb, load_vrm_bytes,
    load_vrm_file,
};
