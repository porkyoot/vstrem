//! Imperative shell adapters (VRM 0.x/1.0, `wgpu`, `PipeWire`, OSC/VMC, `gilrs`, `evdev`) for `vstrem`.

pub mod error;
pub mod input;
pub mod pipewire_out;
pub mod renderer;
pub mod vrm;

pub use self::error::AdapterError;
pub use self::input::{
    DEFAULT_OSC_PORT, EvdevZoneAdapter, GamepadAdapter, RawGamepadInput, ScreenColorSampler,
    average_rgba_to_lab, decode_vmc_bytes, decode_vmc_message, decode_vmc_packet,
    run_osc_udp_listener,
};
pub use self::pipewire_out::{
    PipeWireConfig, PipeWireProbe, PipeWireTransportMode, PipeWireVideoSink,
    negotiate_transport_mode,
};
pub use self::renderer::{RenderConfig, RenderedFrame, VrmRenderer, request_best_adapter};
pub use self::vrm::{LoadedVrmAsset, build_synthetic_vrm_glb, load_vrm_bytes, load_vrm_file};
