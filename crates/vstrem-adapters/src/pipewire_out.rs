//! Transparent `PipeWire` video output sink with `DMA-BUF` negotiation and real producer stream.

use crate::error::AdapterError;
use crate::pipewire_thread::{PipeWireProducer, PipeWireStreamParams};

/// Detected `PipeWire` runtime and `DMA-BUF` capability probe result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PipeWireProbe {
    /// Whether a local `PipeWire` daemon socket is reachable.
    pub runtime_available: bool,
    /// Whether Wayland + DRM render node `DMA-BUF` export is available.
    pub dmabuf_supported: bool,
}

/// Active frame transport strategy negotiated with `PipeWire`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipeWireTransportMode {
    /// Zero-copy GPU `DMA-BUF` sharing over Wayland/Vulkan when available.
    DmaBuf,
    /// CPU staging `RGBA8` memory buffer stream over `PipeWire`.
    MemoryFallback,
    /// `PipeWire` daemon unreachable; frames are dropped cleanly without blocking.
    Disconnected,
}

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
    /// Prefer zero-copy `DMA-BUF` export when supported.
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

/// Transparent `PipeWire` video output sink accepting premultiplied `Rgba8UnormSrgb` frames.
pub struct PipeWireVideoSink {
    config: PipeWireConfig,
    mode: PipeWireTransportMode,
    producer: Option<PipeWireProducer>,
    frames_submitted: u64,
    last_frame_bytes: usize,
}

impl std::fmt::Debug for PipeWireVideoSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PipeWireVideoSink")
            .field("config", &self.config)
            .field("mode", &self.mode)
            .field("frames_submitted", &self.frames_submitted)
            .field("last_frame_bytes", &self.last_frame_bytes)
            .finish_non_exhaustive()
    }
}

impl PipeWireVideoSink {
    /// Probes `PipeWire` runtime availability and initializes the transparent video sink.
    #[must_use]
    pub fn open(config: PipeWireConfig) -> Self {
        let probe = PipeWireProbe {
            runtime_available: probe_pipewire_runtime(),
            dmabuf_supported: has_dmabuf_env(),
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
            producer,
            frames_submitted: 0,
            last_frame_bytes: 0,
        }
    }

    /// Returns the negotiated transport mode.
    #[must_use]
    pub const fn mode(&self) -> PipeWireTransportMode {
        self.mode
    }

    /// Returns `true` when the sink is actively exporting frames (`DmaBuf` or `MemoryFallback`).
    #[must_use]
    pub const fn is_active(&self) -> bool {
        !matches!(self.mode, PipeWireTransportMode::Disconnected)
    }

    /// Returns the total number of frames submitted to this sink.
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

/// Pure transport negotiation policy between `DMA-BUF`, memory buffer fallback, and `Disconnected`.
#[must_use]
pub const fn negotiate_transport_mode(
    probe: PipeWireProbe,
    prefer_dma_buf: bool,
) -> PipeWireTransportMode {
    if !probe.runtime_available {
        return PipeWireTransportMode::Disconnected;
    }
    if prefer_dma_buf && probe.dmabuf_supported {
        PipeWireTransportMode::DmaBuf
    } else {
        PipeWireTransportMode::MemoryFallback
    }
}

fn probe_pipewire_runtime() -> bool {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR");
    runtime_dir.is_some_and(|dir| {
        let mut path = std::path::PathBuf::from(dir);
        path.push("pipewire-0");
        path.exists()
    })
}

fn has_dmabuf_env() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
        && std::path::Path::new("/dev/dri/renderD128").exists()
}

#[cfg(test)]
mod tests {
    use super::{
        PipeWireConfig, PipeWireProbe, PipeWireTransportMode, PipeWireVideoSink,
        negotiate_transport_mode,
    };
    use crate::error::AdapterError;

    #[test]
    fn negotiates_modes_and_validates_frame_sizes() -> Result<(), AdapterError> {
        let dmabuf = PipeWireProbe {
            runtime_available: true,
            dmabuf_supported: true,
        };
        let mem = PipeWireProbe {
            runtime_available: true,
            dmabuf_supported: false,
        };
        let off = PipeWireProbe {
            runtime_available: false,
            dmabuf_supported: true,
        };
        assert_eq!(
            negotiate_transport_mode(dmabuf, true),
            PipeWireTransportMode::DmaBuf
        );
        assert_eq!(
            negotiate_transport_mode(mem, true),
            PipeWireTransportMode::MemoryFallback
        );
        assert_eq!(
            negotiate_transport_mode(off, true),
            PipeWireTransportMode::Disconnected
        );

        let mut sink = PipeWireVideoSink::open(PipeWireConfig {
            width: 4,
            height: 4,
            ..PipeWireConfig::default()
        });
        assert_eq!(
            sink.is_active(),
            !matches!(sink.mode(), PipeWireTransportMode::Disconnected)
        );
        assert!(sink.submit_rgba_frame(4, 4, &[0_u8; 8]).is_err());
        sink.submit_rgba_frame(4, 4, &[0_u8; 64])?;
        assert_eq!(sink.frames_submitted(), 1);
        Ok(())
    }
}
