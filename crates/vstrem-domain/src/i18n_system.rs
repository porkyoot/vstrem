//! Plane 1 (`Fond`) Fluent i18n keys for Destination 6 (`System`, `screen-14`).

use serde::{Deserialize, Serialize};

/// Strongly typed Fluent keys for Destination 6 (`System`, `screen-14`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SystemI18nKey {
    /// Screen 14 left inspector title.
    InspectorTitle,
    /// Card 1: Frame Time & Linux Media Stack.
    CardFrameMedia,
    /// Card 2: Network Ports & OSC Throughput.
    CardNetworkOsc,
    /// Card 3: Global VRM Safeguards.
    CardVrmSafeguards,
    /// CPU/GPU frame time sparkline badge.
    CpuGpuFrameTime,
    /// Target FPS cap label.
    TargetFpsCap,
    /// 60 Hz FPS cap option.
    Fps60,
    /// 90 Hz FPS cap option.
    Fps90,
    /// 120 Hz FPS cap option.
    Fps120,
    /// `PipeWire` health badge.
    HealthPipeWire,
    /// DMA-BUF `FourCC` health badge.
    HealthDmaBuf,
    /// IPC Unix socket latency badge.
    HealthIpcLatency,
    /// Active transmitted OSC parameters counter badge.
    OscActiveParams,
    /// OSC In port field/badge.
    PortOscIn,
    /// OSC Out port field/badge.
    PortOscOut,
    /// IPC / WS port field/badge.
    PortIpcWs,
    /// VRAM/Texture cap label.
    VramCapLabel,
    /// VRAM cap: Native.
    VramNative,
    /// VRAM cap: 2K.
    Vram2K,
    /// VRAM cap: 4K.
    Vram4K,
    /// Auto-Normalize VRM T-Pose switch.
    SafeguardAutoNormalizeTPose,
    /// Strict VRM 1.0 License Check switch.
    SafeguardStrictVrm1License,
    /// Purge Shader Cache button.
    ActionPurgeShaderCache,
    /// Kitty TUI terminal organism accessible role.
    TuiTerminalRole,
    /// TUI search bar label/placeholder.
    TuiSearchPlaceholder,
    /// Log level filter: ALL.
    TuiLevelAll,
    /// Log level filter: TRACE.
    TuiLevelTrace,
    /// Log level filter: DEBUG.
    TuiLevelDebug,
    /// Log level filter: INFO.
    TuiLevelInfo,
    /// Log level filter: WARN.
    TuiLevelWarn,
    /// Log level filter: ERROR.
    TuiLevelError,
    /// Action: Copy Selected log lines.
    TuiCopySelected,
    /// Action: Copy All log lines.
    TuiCopyAll,
    /// Action: Export (Scrub IPs & Paths).
    TuiExportScrubbed,
}

impl SystemI18nKey {
    /// Complete key-to-Fluent-ID lookup table for `System`.
    pub const ENTRIES: &[(Self, &str)] = &[
        (Self::InspectorTitle, "sys-inspector-title"),
        (Self::CardFrameMedia, "sys-card-frame-media"),
        (Self::CardNetworkOsc, "sys-card-network-osc"),
        (Self::CardVrmSafeguards, "sys-card-vrm-safeguards"),
        (Self::CpuGpuFrameTime, "sys-cpu-gpu-frame-time"),
        (Self::TargetFpsCap, "sys-target-fps-cap"),
        (Self::Fps60, "sys-fps-60"),
        (Self::Fps90, "sys-fps-90"),
        (Self::Fps120, "sys-fps-120"),
        (Self::HealthPipeWire, "sys-health-pipewire"),
        (Self::HealthDmaBuf, "sys-health-dma-buf"),
        (Self::HealthIpcLatency, "sys-health-ipc-latency"),
        (Self::OscActiveParams, "sys-osc-active-params"),
        (Self::PortOscIn, "sys-port-osc-in"),
        (Self::PortOscOut, "sys-port-osc-out"),
        (Self::PortIpcWs, "sys-port-ipc-ws"),
        (Self::VramCapLabel, "sys-vram-cap-label"),
        (Self::VramNative, "sys-vram-native"),
        (Self::Vram2K, "sys-vram-2k"),
        (Self::Vram4K, "sys-vram-4k"),
        (Self::SafeguardAutoNormalizeTPose, "sys-safeguard-tpose"),
        (Self::SafeguardStrictVrm1License, "sys-safeguard-license"),
        (Self::ActionPurgeShaderCache, "sys-purge-shader-cache"),
        (Self::TuiTerminalRole, "sys-tui-terminal-role"),
        (Self::TuiSearchPlaceholder, "sys-tui-search-placeholder"),
        (Self::TuiLevelAll, "sys-tui-level-all"),
        (Self::TuiLevelTrace, "sys-tui-level-trace"),
        (Self::TuiLevelDebug, "sys-tui-level-debug"),
        (Self::TuiLevelInfo, "sys-tui-level-info"),
        (Self::TuiLevelWarn, "sys-tui-level-warn"),
        (Self::TuiLevelError, "sys-tui-level-error"),
        (Self::TuiCopySelected, "sys-tui-copy-selected"),
        (Self::TuiCopyAll, "sys-tui-copy-all"),
        (Self::TuiExportScrubbed, "sys-tui-export-scrubbed"),
    ];

    /// Returns the canonical Fluent ID for this key.
    #[must_use]
    pub fn ftl_id(self) -> &'static str {
        Self::ENTRIES
            .iter()
            .find_map(|(k, id)| if *k == self { Some(*id) } else { None })
            .unwrap_or("unknown")
    }
}

#[cfg(test)]
mod tests {
    use super::SystemI18nKey;

    #[test]
    fn system_entries_round_trip() {
        for &(k, id) in SystemI18nKey::ENTRIES {
            assert_eq!(k.ftl_id(), id);
        }
    }
}
