//! Pure system runtime, network port, and VRM safeguard configuration (`screen-14`).

use serde::{Deserialize, Serialize};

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
    use super::{SystemRuntimeConfig, VramTextureCap};

    #[test]
    fn default_system_runtime_config_matches_site_spec() {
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
