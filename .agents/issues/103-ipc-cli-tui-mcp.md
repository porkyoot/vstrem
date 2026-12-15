# Issue 103 — Phase 1.3 : IPC, OSC, `vstremctl` CLI, `rmcp` MCP Server & Solarized TUI

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.3
- **Status**: `DONE`
- **Skills**: `tdd-mutants-100`, `property-based-testing`, `rust-best-practices`, `rust-review`

## Goal

Build the complete headless control and observability plane so `vstrem` can be inspected and piloted cleanly from the terminal, scripts, Stream Decks/OSC bridges, and AI agents (via MCP) before any GUI exists.

## Scope

- **`crates/vstrem-ipc`**:
  - Pure bidirectional OSC (`rosc`) address/argument codec mapping cleanly to/from `DomainEvent` (VMC/VRM tracking, expressions, wind, lighting, camera, props, Stage FX).
  - Versioned Unix domain socket framing protocol with strict payload bounds and zero panics on malformed input.
  - Typed `rmcp` Model Context Protocol (MCP) tool definitions and read-only state resource schemas covering all 7 subsystems + camera + VRM loading.
- **`crates/vstremctl` (CLI & MCP Binary)**:
  - Scriptable `clap` CLI subcommands (`load`, `camera`, `pose`, `expr`, `wind`, `light`, `prop`, `fx`, `rig`, `status`, `top`).
  - `vstremctl mcp` stdio server forwarding validated tool calls over Unix IPC.
- **`crates/vstrem-telemetry` (Live Solarized TUI Cockpit)**:
  - Complete the live interactive `ratatui` + `tui-logger` cockpit (`vstrem --tui` / `vstremctl top`) displaying frame pacing, subsystem timings, active Stage FX count, OSC/IPC event counters, and filterable log levels styled strictly from `vstrem-tokens` Solarized CIELAB.
  - Keep the metric ring buffer and TUI state reducer 100% pure and verified headlessly with `ratatui::backend::TestBackend`.

## Acceptance Criteria

- [x] `proptest` round-trip and malformed-packet fuzzing on OSC, Unix IPC, and MCP codecs.
- [x] Headless `TestBackend` tests assert real rendered telemetry metrics and log filtering behavior.
- [x] Pure codec modules in `vstrem-ipc` and pure TUI reducer/ring-buffer modules achieve **100% `cargo-mutants` kill rate (0 survivors)**.
- [x] `mise exec -- task check` passes with 0 warnings and 0 violations.

## Closing Report (Phase 1.3)

- **Core Extensions (`vstrem-domain`, `vstrem-core`)**:
  - Added `AppEvent::SetBreathing`, `AppEvent::RecalibratePose`, `AppEvent::ClearStageFx`, and `AppEvent::SetPeripheralMode` (with `mode_override` on `PeripheralRigState`) so 100% of `vstrem-core` is pilotable via IPC, CLI, OSC, and MCP.
- **IPC, OSC & MCP Protocol Crate (`crates/vstrem-ipc`)**:
  - Implemented versioned newline-delimited JSON framing (`PROTOCOL_VERSION = 1`, `MAX_FRAME_BYTES = 1 MiB`), `$XDG_RUNTIME_DIR/vstrem.sock` resolution with sanitized `/tmp/vstrem-<user>.sock` fallback, pure validation/translation (`IpcCommand -> TranslatedCommand`), bidirectional `rosc` OSC codec, declarative 18-tool MCP catalog + `vstrem://state` URI + `mcp_tool_to_ipc` decoder, and thin async Tokio Unix socket transport.
- **Solarized TUI Cockpit (`crates/vstrem-telemetry`)**:
  - Added pure `FrameMetricsRing`, `TelemetrySnapshot`, `TuiKeyAction` / `TuiDashboardState::reduce_action`, and `render_dashboard` (real-time header with `.vrm`, FPS/frame-time, OSC & PipeWire status, camera preset/aspect, emotion, wind, CIELAB swatch + interactive `TuiLoggerSmartWidget` styled strictly from `vstrem-tokens`), verified headlessly with `ratatui::backend::TestBackend`.
- **CLI, TUI & MCP Binary (`crates/vstremctl`)**:
  - Implemented complete `clap` CLI (`avatar load`, `status [--json]`, `camera preset|save|orbit|fov|aspect`, `expression set|wink|blink`, `motion breathing|recalibrate`, `wind`, `light ambient|effect`, `prop toggle`, `fx spawn|clear`, `rig`, `log level`, `tui`/`top`, `mcp`) and `rmcp` stdio MCP server (`VstremMcpServer`).
- **Headless Runtime & E2E Integration (`crates/vstrem`)**:
  - Connected `HeadlessActor` + `run_ipc_server` over Unix domain sockets with 60 Hz deterministic ticking, dynamic `TelemetryReloadHandle` updates, and end-to-end `vstremctl` (CLI + MCP) <-> `vstrem` integration tests on a temporary socket.
- **Quality Gates**:
  - `mise exec -- task check`: **GREEN** (`cargo fmt`, `taplo fmt`, `cargo clippy -- -D warnings`, `garde check`, `cargo deny check`, `cargo nextest run`).
  - `cargo mutants` (100% kill rate, 0 survivors):
    - `vstrem-ipc` pure modules: **114 tested — 95 caught, 19 unviable, 0 missed**.
    - `vstrem-telemetry` pure modules (`metrics_ring.rs`, `dashboard_state.rs`): **37 tested — 36 caught, 1 unviable, 0 missed**.
    - `vstrem-core` updated modules: **190 tested — 181 caught, 9 unviable, 0 missed**.
