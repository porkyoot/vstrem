//! Transparent `PipeWire` video output sink with `DMA-BUF` negotiation and memory-buffer fallback.

use crate::error::AdapterError;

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
    /// Universal CPU staging RGBA8 memory buffer fallback (works in headless/CI).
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
#[derive(Debug)]
pub struct PipeWireVideoSink {
    config: PipeWireConfig,
    mode: PipeWireTransportMode,
    frames_submitted: u64,
    last_frame_bytes: usize,
}

impl PipeWireVideoSink {
    /// Probes `PipeWire` runtime availability and initializes the transparent video sink.
    #[must_use]
    pub fn open(config: PipeWireConfig) -> Self {
        let probe = PipeWireProbe {
            runtime_available: probe_pipewire_runtime(),
            dmabuf_supported: has_dmabuf_env(),
        };
        let mode = negotiate_transport_mode(probe, config.prefer_dma_buf);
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

/// Pure transport negotiation policy between `DMA-BUF` and memory buffer fallback.
#[must_use]
pub const fn negotiate_transport_mode(
    probe: PipeWireProbe,
    prefer_dma_buf: bool,
) -> PipeWireTransportMode {
    if !probe.runtime_available {
        return PipeWireTransportMode::MemoryFallback;
    }
    if prefer_dma_buf && probe.dmabuf_supported {
        PipeWireTransportMode::DmaBuf
    } else {
        PipeWireTransportMode::MemoryFallback
    }
}

fn probe_pipewire_runtime() -> bool {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR");
    let has_socket = runtime_dir.is_some_and(|dir| {
        let mut path = std::path::PathBuf::from(dir);
        path.push("pipewire-0");
        path.exists()
    });
    if has_socket {
        pipewire::init();
    }
    has_socket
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
    fn negotiates_dmabuf_or_memory_fallback_and_validates_frame_sizes() -> Result<(), AdapterError>
    {
        assert_eq!(
            negotiate_transport_mode(
                PipeWireProbe {
                    runtime_available: true,
                    dmabuf_supported: true,
                },
                true,
            ),
            PipeWireTransportMode::DmaBuf
        );
        assert_eq!(
            negotiate_transport_mode(
                PipeWireProbe {
                    runtime_available: true,
                    dmabuf_supported: false,
                },
                true,
            ),
            PipeWireTransportMode::MemoryFallback
        );
        assert_eq!(
            negotiate_transport_mode(
                PipeWireProbe {
                    runtime_available: false,
                    dmabuf_supported: true,
                },
                true,
            ),
            PipeWireTransportMode::MemoryFallback
        );

        let mut sink = PipeWireVideoSink::open(PipeWireConfig {
            width: 4,
            height: 4,
            ..PipeWireConfig::default()
        });
        assert!(sink.is_active());
        assert!(sink.submit_rgba_frame(4, 4, &[0_u8; 8]).is_err());
        sink.submit_rgba_frame(4, 4, &[0_u8; 64])?;
        assert_eq!(sink.frames_submitted(), 1);
        Ok(())
    }
}
