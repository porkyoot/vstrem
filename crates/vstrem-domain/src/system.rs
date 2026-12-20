//! Pure system runtime, network port, and VRM safeguard configuration (`screen-14`).

use serde::{Deserialize, Serialize};

/// Active video frame transport negotiated with `PipeWire` (`ADR-0004` honest telemetry).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PipeWireTransportMode {
    /// True zero-copy GPU `SPA_DATA_DmaBuf` file-descriptor export.
    DmaBuf,
    /// CPU staging readback (`map_async`) copied into `PipeWire` shared memory (`MAP_BUFFERS`).
    CpuShmRgba,
    /// `PipeWire` daemon unreachable or stream inactive.
    #[default]
    Disconnected,
}

impl PipeWireTransportMode {
    /// Returns `true` when frames are actively exported (`DmaBuf` or `CpuShmRgba`).
    #[must_use]
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::Disconnected)
    }

    /// Returns `true` strictly when a GPU `DMA-BUF` file descriptor was negotiated.
    #[must_use]
    pub const fn is_zero_copy_dmabuf(self) -> bool {
        matches!(self, Self::DmaBuf)
    }

    /// Honest status badge readout for `screen-14` (`System & Linux Media`).
    #[must_use]
    pub const fn badge_label(self) -> &'static str {
        match self {
            Self::DmaBuf => "OK · DMA-BUF",
            Self::CpuShmRgba => "OK · CPU SHM",
            Self::Disconnected => "DISCONNECTED",
        }
    }
}

/// VRAM / texture resolution cap (`screen-14` Global VRM Safeguards).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum VramTextureCap {
    /// Uncapped native texture resolution.
    Native,
    /// Clamped to 2048px maximum texture dimension.
    #[default]
    Cap2K,
    /// Clamped to 4096px maximum texture dimension.
    Cap4K,
}

/// Staged system, Linux media, and OSC/IPC network configuration (`screen-14`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SystemRuntimeConfig {
    /// Target frame-rate cap (`60`, `90`, or `120` Hz).
    pub target_fps_cap: u16,
    /// Incoming UDP OSC port (default `39539`).
    pub osc_in_port: u16,
    /// Outgoing UDP OSC port (default `9001`).
    pub osc_out_port: u16,
    /// Local IPC / WebSocket port (default `7842`).
    pub ipc_ws_port: u16,
    /// Maximum VRAM texture resolution cap.
    pub vram_cap: VramTextureCap,
    /// Automatically normalize VRM T-pose on import.
    pub auto_normalize_tpose: bool,
    /// Enforce strict VRM 1.0 license metadata checks.
    pub strict_vrm1_license: bool,
}

impl Default for SystemRuntimeConfig {
    fn default() -> Self {
        Self {
            target_fps_cap: 90,
            osc_in_port: 39539,
            osc_out_port: 9001,
            ipc_ws_port: 7842,
            vram_cap: VramTextureCap::Cap2K,
            auto_normalize_tpose: true,
            strict_vrm1_license: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PipeWireTransportMode, SystemRuntimeConfig, VramTextureCap};

    #[test]
    fn default_system_runtime_config_matches_site_spec() {
        assert!(!PipeWireTransportMode::default().is_active());
        assert!(!PipeWireTransportMode::Disconnected.is_zero_copy_dmabuf());
        assert!(PipeWireTransportMode::CpuShmRgba.is_active());
        assert!(!PipeWireTransportMode::CpuShmRgba.is_zero_copy_dmabuf());
        assert!(PipeWireTransportMode::DmaBuf.is_active());
        assert!(PipeWireTransportMode::DmaBuf.is_zero_copy_dmabuf());
        assert_eq!(PipeWireTransportMode::DmaBuf.badge_label(), "OK · DMA-BUF");
        assert_eq!(
            PipeWireTransportMode::CpuShmRgba.badge_label(),
            "OK · CPU SHM"
        );
        assert_eq!(
            PipeWireTransportMode::Disconnected.badge_label(),
            "DISCONNECTED"
        );

        let cfg = SystemRuntimeConfig::default();
        assert_eq!(cfg.target_fps_cap, 90);
        assert_eq!(cfg.osc_in_port, 39539);
        assert_eq!(cfg.osc_out_port, 9001);
        assert_eq!(cfg.ipc_ws_port, 7842);
        assert_eq!(cfg.vram_cap, VramTextureCap::Cap2K);
        assert!(cfg.auto_normalize_tpose);
        assert!(cfg.strict_vrm1_license);
    }
}
