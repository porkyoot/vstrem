//! Plane 1 (`Fond`) Fluent i18n keys for Destination 6 (`System`, `screen-14`).

define_i18n_enum! {
    /// Strongly typed Fluent keys for Destination 6 (`System`, `screen-14`).
    pub enum SystemI18nKey {
        /// Screen 14 left inspector title.
        InspectorTitle => "sys-inspector-title",
        /// Card 1: Frame Time & Linux Media Stack.
        CardFrameMedia => "sys-card-frame-media",
        /// Card 2: Network Ports & OSC Throughput.
        CardNetworkOsc => "sys-card-network-osc",
        /// Card 3: Global VRM Safeguards.
        CardVrmSafeguards => "sys-card-vrm-safeguards",
        /// CPU/GPU frame time sparkline badge.
        CpuGpuFrameTime => "sys-cpu-gpu-frame-time",
        /// Target FPS cap label.
        TargetFpsCap => "sys-target-fps-cap",
        /// 60 Hz FPS cap option.
        Fps60 => "sys-fps-60",
        /// 90 Hz FPS cap option.
        Fps90 => "sys-fps-90",
        /// 120 Hz FPS cap option.
        Fps120 => "sys-fps-120",
        /// `PipeWire` health badge.
        HealthPipeWire => "sys-health-pipewire",
        /// DMA-BUF `FourCC` health badge.
        HealthDmaBuf => "sys-health-dma-buf",
        /// IPC Unix socket latency badge.
        HealthIpcLatency => "sys-health-ipc-latency",
        /// Active transmitted OSC parameters counter badge.
        OscActiveParams => "sys-osc-active-params",
        /// OSC In port field/badge.
        PortOscIn => "sys-port-osc-in",
        /// OSC Out port field/badge.
        PortOscOut => "sys-port-osc-out",
        /// IPC / WS port field/badge.
        PortIpcWs => "sys-port-ipc-ws",
        /// VRAM/Texture cap label.
        VramCapLabel => "sys-vram-cap-label",
        /// VRAM cap: Native.
        VramNative => "sys-vram-native",
        /// VRAM cap: 2K.
        Vram2K => "sys-vram-2k",
        /// VRAM cap: 4K.
        Vram4K => "sys-vram-4k",
        /// Auto-Normalize VRM T-Pose switch.
        SafeguardAutoNormalizeTPose => "sys-safeguard-tpose",
        /// Strict VRM 1.0 License Check switch.
        SafeguardStrictVrm1License => "sys-safeguard-license",
        /// Purge Shader Cache button.
        ActionPurgeShaderCache => "sys-purge-shader-cache",
        /// Kitty TUI terminal organism accessible role.
        TuiTerminalRole => "sys-tui-terminal-role",
        /// TUI search bar label/placeholder.
        TuiSearchPlaceholder => "sys-tui-search-placeholder",
        /// Log level filter: ALL.
        TuiLevelAll => "sys-tui-level-all",
        /// Log level filter: TRACE.
        TuiLevelTrace => "sys-tui-level-trace",
        /// Log level filter: DEBUG.
        TuiLevelDebug => "sys-tui-level-debug",
        /// Log level filter: INFO.
        TuiLevelInfo => "sys-tui-level-info",
        /// Log level filter: WARN.
        TuiLevelWarn => "sys-tui-level-warn",
        /// Log level filter: ERROR.
        TuiLevelError => "sys-tui-level-error",
        /// Action: Copy Selected log lines.
        TuiCopySelected => "sys-tui-copy-selected",
        /// Action: Copy All log lines.
        TuiCopyAll => "sys-tui-copy-all",
        /// Action: Export (Scrub IPs & Paths).
        TuiExportScrubbed => "sys-tui-export-scrubbed",
    }
}

#[cfg(test)]
mod tests {
    use super::SystemI18nKey;

    #[test]
    fn system_keys_map_to_non_empty_kebab_ids() {
        assert_ne!(SystemI18nKey::ALL, []);
        for &key in SystemI18nKey::ALL {
            assert_ne!(key.ftl_id(), "");
        }
    }
}
