//! Transparent `PipeWire` video output sink with honest transport mode reporting (`ADR-0004`).

pub use vstrem_domain::PipeWireTransportMode;

use crate::error::AdapterError;
pub use crate::pipewire_pod::{PipeWireProbe, negotiate_transport_mode};
use crate::pipewire_pod::{PipeWireStreamParams, probe_pipewire_runtime};
use crate::pipewire_thread::PipeWireProducer;

/// Configuration for the `PipeWire` transparent video output node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeWireConfig {
    /// Stream node name advertised to `PipeWire` / OBS Studio.
    pub node_name: String,
    /// Video frame width in pixels.
    pub width: u32,
    /// Video frame height in pixels.
    pub height: u32,
    /// Target frame rate in frames per second.
    pub fps: u32,
    /// Prefer zero-copy `DMA-BUF` export when a GPU `fd` exporter is provided.
    pub prefer_dma_buf: bool,
}

impl Default for PipeWireConfig {
    fn default() -> Self {
        Self {
            node_name: "vstrem-avatar".to_owned(),
            width: 1280,
            height: 720,
            fps: 60,
            prefer_dma_buf: true,
        }
    }
}

/// Transparent `PipeWire` video output sink accepting premultiplied `Rgba8UnormSrgb` frames
/// via `MAP_BUFFERS` (`CpuShmRgba`).
pub struct PipeWireVideoSink {
    config: PipeWireConfig,
    mode: PipeWireTransportMode,
    enabled: bool,
    producer: Option<PipeWireProducer>,
    frames_submitted: u64,
    last_frame_bytes: usize,
}

impl std::fmt::Debug for PipeWireVideoSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PipeWireVideoSink")
            .field("config", &self.config)
            .field("mode", &self.mode)
            .field("enabled", &self.enabled)
            .field("frames_submitted", &self.frames_submitted)
            .field("last_frame_bytes", &self.last_frame_bytes)
            .finish_non_exhaustive()
    }
}

impl PipeWireVideoSink {
    /// Probes `PipeWire` runtime availability and initializes the transparent `MAP_BUFFERS` video sink.
    #[must_use]
    pub fn open(config: PipeWireConfig) -> Self {
        let probe = PipeWireProbe {
            runtime_available: probe_pipewire_runtime(),
            // `PipeWireProducer` transfers CPU readback buffers via `MAP_BUFFERS` (`SPA_DATA_MemPtr`/`MemFd`),
            // never a raw GPU `SPA_DATA_DmaBuf` fd. Report this honestly (`ADR-0004`).
            dmabuf_fd_exported: false,
        };
        let mut mode = negotiate_transport_mode(probe, config.prefer_dma_buf);
        let producer = if mode == PipeWireTransportMode::Disconnected {
            None
        } else {
            let params = PipeWireStreamParams {
                node_name: config.node_name.clone(),
                width: config.width,
                height: config.height,
                fps: config.fps,
            };
            match PipeWireProducer::spawn(params) {
                Ok(prod) => Some(prod),
                Err(err) => {
                    tracing::warn!(error = %err, "pipewire_producer_connect_failed_disconnected");
                    mode = PipeWireTransportMode::Disconnected;
                    None
                }
            }
        };
        tracing::info!(
            node = %config.node_name,
            width = config.width,
            height = config.height,
            mode = ?mode,
            "pipewire_video_sink_initialized"
        );
        Self {
            config,
            mode,
            enabled: true,
            producer,
            frames_submitted: 0,
            last_frame_bytes: 0,
        }
    }

    /// Returns the honestly negotiated transport mode.
    #[must_use]
    pub const fn mode(&self) -> PipeWireTransportMode {
        if self.enabled {
            self.mode
        } else {
            PipeWireTransportMode::Disconnected
        }
    }

    /// Enables or suspends frame export (`shell.virtual_camera_enabled`).
    pub const fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Returns whether virtual camera output is currently enabled and connected.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.enabled && self.mode.is_active()
    }

    /// Returns the total number of frames submitted to this sink while enabled.
    #[must_use]
    pub const fn frames_submitted(&self) -> u64 {
        self.frames_submitted
    }

    /// Submits a tightly packed premultiplied `RGBA8` frame to the `PipeWire` video node.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::PipeWire`] if the buffer length does not match `width * height * 4`.
    pub fn submit_rgba_frame(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), AdapterError> {
        let expected = usize::try_from(width)
            .unwrap_or(0)
            .saturating_mul(usize::try_from(height).unwrap_or(0))
            .saturating_mul(4);
        if rgba.len() != expected {
            return Err(AdapterError::PipeWire(format!(
                "RGBA frame size mismatch: got {}, expected {expected}",
                rgba.len()
            )));
        }
        if !self.enabled {
            return Ok(());
        }
        self.last_frame_bytes = rgba.len();
        self.frames_submitted = self.frames_submitted.saturating_add(1);
        if let Some(producer) = &self.producer {
            producer.push_latest_frame(rgba);
        }
        tracing::trace!(
            node = %self.config.node_name,
            frame = self.frames_submitted,
            bytes = rgba.len(),
            mode = ?self.mode,
            "pipewire_frame_submitted"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PipeWireConfig, PipeWireProbe, PipeWireTransportMode, PipeWireVideoSink,
        negotiate_transport_mode,
    };
    use crate::error::AdapterError;

    const REAL: PipeWireProbe = PipeWireProbe {
        runtime_available: true,
        dmabuf_fd_exported: true,
    };
    const CPU: PipeWireProbe = PipeWireProbe {
        runtime_available: true,
        dmabuf_fd_exported: false,
    };
    const OFF: PipeWireProbe = PipeWireProbe {
        runtime_available: false,
        dmabuf_fd_exported: true,
    };

    #[test]
    fn negotiates_honest_modes_never_faking_dmabuf_and_supports_suspend() -> Result<(), AdapterError>
    {
        assert_eq!(
            negotiate_transport_mode(REAL, true),
            PipeWireTransportMode::DmaBuf
        );
        assert_eq!(
            negotiate_transport_mode(REAL, false),
            PipeWireTransportMode::CpuShmRgba
        );
        assert_eq!(
            negotiate_transport_mode(CPU, true),
            PipeWireTransportMode::CpuShmRgba
        );
        assert_eq!(
            negotiate_transport_mode(OFF, true),
            PipeWireTransportMode::Disconnected
        );

        let mut sink = PipeWireVideoSink::open(PipeWireConfig {
            width: 4,
            height: 4,
            ..PipeWireConfig::default()
        });
        assert!(!sink.mode().is_zero_copy_dmabuf());
        assert_eq!(sink.is_active(), sink.mode().is_active());
        assert!(sink.submit_rgba_frame(4, 4, &[0_u8; 8]).is_err());
        sink.submit_rgba_frame(4, 4, &[0_u8; 64])?;
        assert_eq!(sink.frames_submitted(), 1);

        sink.set_enabled(false);
        assert!(!sink.is_active() && sink.mode() == PipeWireTransportMode::Disconnected);
        sink.submit_rgba_frame(4, 4, &[0_u8; 64])?;
        assert_eq!(sink.frames_submitted(), 1);
        Ok(())
    }
}
