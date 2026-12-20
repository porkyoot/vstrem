//! Typed error hierarchy for `vstrem-adapters` imperative shell operations.

use thiserror::Error;

/// Error returned by VRM loading, `wgpu` rendering, `PipeWire`, OSC, or peripheral adapters.
#[derive(Debug, Error)]
pub enum AdapterError {
    /// Failed to read a `.vrm` file from disk.
    #[error("failed to read VRM file `{path}`: {source}")]
    VrmIo {
        /// Path that failed to open or read.
        path: String,
        /// Underlying OS I/O error.
        #[source]
        source: std::io::Error,
    },
    /// Malformed or unsupported glTF / VRM container structure.
    #[error("invalid VRM asset: {0}")]
    VrmParse(String),
    /// Failed to initialize a `wgpu` adapter, device, or surface.
    #[error("GPU initialization failed: {0}")]
    GpuInit(String),
    /// Failed during offscreen or surface GPU rendering.
    #[error("GPU render failed: {0}")]
    GpuRender(String),
    /// `PipeWire` video output initialization or submission error.
    #[error("PipeWire output error: {0}")]
    PipeWire(String),
    /// OSC UDP socket bind or receive error.
    #[error("OSC UDP error: {0}")]
    Osc(String),
    /// Gamepad or `evdev` peripheral error.
    #[error("peripheral adapter error: {0}")]
    Peripheral(String),
    /// Screen color sampling error.
    #[error("screen color sampler error: {0}")]
    ScreenSample(String),
    /// Native `V4L2` camera capture or pixel-format decoding error.
    #[error("camera capture error: {0}")]
    Camera(String),
    /// Requested `V4L2` device is already locked by another `mmap` stream owner.
    #[error("V4L2 camera device `{0}` is already exclusively locked")]
    CameraBusy(String),
}

#[cfg(feature = "wgpu-renderer")]
impl From<vstrem_vrm::VrmError> for AdapterError {
    fn from(err: vstrem_vrm::VrmError) -> Self {
        Self::VrmParse(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::AdapterError;

    #[test]
    fn formats_adapter_error_messages() {
        let parse_err = AdapterError::VrmParse("missing VRM extension".to_owned());
        assert!(parse_err.to_string().contains("missing VRM extension"));

        let gpu_err = AdapterError::GpuInit("no adapter".to_owned());
        assert!(gpu_err.to_string().contains("no adapter"));
    }
}
